// SPDX-License-Identifier: AGPL-3.0-only
// No listener, screen, physical input or real clipboard is opened by this test.
#include <winsock2.h>
#include "CoduxPipe.h"
#include "CoduxUpload.h"
#include "managed_media.h"
#include <iostream>
#include <filesystem>
#include <fstream>
#include <cstdlib>

using namespace tv;
#define CHECK(c) do{if(!(c)){std::fprintf(stderr,"managed host test failed at line %d\n",__LINE__);std::abort();}}while(false)

int main(int argc,char** argv){
    namespace files=std::filesystem;
    auto folder=files::temp_directory_path()/("codux-test-"+settings::generateLocalKey());
    CHECK(files::create_directory(folder));
    CHECK(SetEnvironmentVariableW(L"TMP",folder.c_str()));
    {
        host_detail::HostState state(folder.wstring());
        if (argc==2 && std::string(argv[1])=="--pipe-fixture") {
            std::string line;
            CHECK(std::getline(std::cin,line));
            auto bind=JsonDoc::parse(line);
            CHECK(bind.root().str("type")=="codux.desktop.bind.v1");
            std::unique_ptr<media_fixture::Fixture> media;
            if (bind.root().str("origin")=="https://unreachable.invalid:8443") {
                std::cout<<"codux.desktop.routeUnavailable"<<std::endl;
                return 3;
            }
            if (bind.root().str("origin")=="https://coduxchart.localhost:8443") {
                auto root=_wgetenv(L"CODUX_MACHINE_SMOKE_ROOT");
                CHECK(root);
                media=std::make_unique<media_fixture::Fixture>(state,files::path(root)/"media");
                CHECK(media->start());
            }
            std::cout<<"codux.desktop.ready.v1 "<<bind.root().str("origin")<<std::endl;
            while(std::getline(std::cin,line)){
                auto request=JsonDoc::parse(line);
                bool ok=codux::command(state,request.root(),folder.wstring());
                std::cout<<(ok?"ok":"rejected")<<std::endl;
            }
            codux::closeAll(state);
            CHECK(state.launches.empty());
        } else {
            const std::string id="ece2e9d5-15fc-4ecb-a050-9662ddc13a01";
            const auto ticket=settings::generateLocalKey();
            auto doc=MutJsonDoc::object();
            doc.root().set("type","open").set("owner","old").set("launchId",id).set("ticket",ticket);
            auto cmd=JsonDoc::parse(doc.dump());
            CHECK(codux::command(state,cmd.root(),folder.wstring()));
            CHECK(!codux::command(state,cmd.root(),folder.wstring()));
            auto request=[&](std::string suffix){
                http::Request r;
                r.path="/codux/"+id+"/"+suffix;
                r.method="GET";
                return r;
            };
            http::Response res;
            auto first=request("");
            CHECK(!codux::authorize(state,first,res));
            first=request("");
            first.headers["authorization"]="Bearer "+ticket;
            CHECK(codux::authorize(state,first,res));
            auto cookie=res.headers["Set-Cookie"];
            CHECK((cookie.find("HttpOnly")!=std::string::npos) && (cookie.find("Secure")==std::string::npos) &&
                (cookie.find("SameSite=Strict")!=std::string::npos) && cookie.find(ticket)==std::string::npos);
            auto retry=request("");
            retry.headers["authorization"]="Bearer "+ticket;
            CHECK(!codux::authorize(state,retry,res));
            auto other=request("api/update/install");
            other.headers["cookie"]=cookie;
            CHECK(!codux::authorize(state,other,res));
            auto upload=request("api/files/upload");
            upload.method="POST";
            upload.headers["cookie"]=cookie;
            upload.headers["x-codux-epoch"]="1";
            auto before=upload;
            CHECK(!codux::authorize(state,before,res));
            auto grant=first.grant;
            CHECK(grant->commit("viewer",grant->offer()));
            CHECK(codux::authorize(state,upload,res));
            CHECK(upload.path=="/api/files/upload");
            auto& transfer=static_cast<codux::Desktop&>(*grant).transfer;
            Transfer::UploadFile file;
            uint64_t bytes=0;
            auto destination=[&] {return transfer.createUploadFile("kept.txt","downloads",file);};
            auto data=[](auto sink){return sink("keep",4);};
            CHECK(codux::receiveUpload(upload,res,data,transfer,file,bytes,destination));
            CHECK(bytes==4 && files::file_size(file.path)==4);
            CHECK(files::path(file.path).parent_path()==folder);
            unsigned releases=0;
            auto delayed=[&](auto sink) {
                CHECK(sink("drop",4));
                CHECK(grant->control("viewer","release",1,false,[&]{++releases;}));
                CHECK(grant->control("viewer","acquire",2,true,[]{}));
                return true;
            };
            CHECK(!codux::receiveUpload(upload,res,delayed,transfer,file,bytes,[]{
                CHECK(false);return false;
            }));
            CHECK(releases==1);
            CHECK(std::distance(files::directory_iterator(folder),files::directory_iterator{})==1);
            std::ifstream input(file.path);
            std::string stored;
            input>>stored;
            CHECK(stored=="keep");
            input.close();
            CHECK(files::remove(file.path));
            CHECK(!codux::closeLaunch(state,id,"new"));
            CHECK(codux::closeLaunch(state,id,"old"));
            CHECK(codux::closeLaunch(state,id,"old"));
            auto stale=request("api/status");
            stale.headers["cookie"]=cookie;
            CHECK(!codux::authorize(state,stale,res));
            CHECK(!grant->write(3,[]{}));
            std::puts("managed_host_ok single-use cookie revoked upload committed staged-cleanup");
        }
    }
    CHECK(files::is_empty(folder));
    CHECK(files::remove(folder));
}
