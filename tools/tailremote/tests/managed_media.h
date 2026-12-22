// SPDX-License-Identifier: AGPL-3.0-only
// Compiled into the *test* executable only. Uses the real TailRTC H.264
// transport and input parser. Frames come from a generated color chart.
// The input sink only counts events. No capture or OS injection is involved.
#pragma once
#include "CoduxPipe.h"
#include <filesystem>
#include <fstream>
#include <thread>

namespace media_fixture {
using namespace tv;
namespace files=std::filesystem;
using host_detail::HostState;
using host_detail::Req;
using host_detail::Res;
using host_detail::replyError;
using host_detail::reply;

inline std::string readFile(const files::path& path) {
    std::ifstream stream(path,std::ios::binary);
    return {std::istreambuf_iterator<char>(stream),{}};
}

class Stream {
    tailrtc_t* rtc=nullptr;
    std::jthread worker;
    files::path root;
    std::shared_ptr<codux::Grant> grant;
    static void count(void* context,UINT count,const INPUT* events) {
        auto self=static_cast<Stream*>(context);
        std::ofstream log(self->root/"received.txt",std::ios::app);
        for(UINT i=0;i<count;++i){
            auto& event=events[i];
            if(event.type==INPUT_KEYBOARD)
                log<<(event.ki.dwFlags&KEYEVENTF_KEYUP?"keyup":"keydown")<<'\n';
            if(event.type==INPUT_MOUSE){
                if(event.mi.dwFlags&MOUSEEVENTF_LEFTDOWN) log<<"down\n";
                if(event.mi.dwFlags&MOUSEEVENTF_LEFTUP) log<<"up\n";
                if(event.mi.dwFlags&MOUSEEVENTF_MOVE) log<<"move\n";
            }
        }
    }
    static void message(void* ctx,const uint8_t* data,size_t len) {
        auto self=static_cast<Stream*>(ctx);
        self->grant->input(self->id,data,len,[&](const uint8_t* bytes,size_t size){
            self->input.receiveBinary(bytes,size);
        });
    }
public:
    const std::string id=settings::generateLocalKey();
    Input input;
    Stream(files::path dir,std::shared_ptr<codux::Grant> g)
      : root(std::move(dir)),grant(std::move(g)),input(RECT{0,0,320,180},count,this) {}
    ~Stream() {
        if (worker.joinable()) {worker.request_stop();worker.join();}
        tailrtc_destroy(rtc);
        input.close();
    }
    bool answer(const std::string& offer,std::string& sdp) {
        tailrtc_config_t config{};
        config.user_data=this;
        config.on_datachannel_message=message;
        config.min_bitrate_bps=300000;
        config.max_bitrate_bps=4000000;
        config.mtu=1200;
        rtc=tailrtc_create(&config);
        if(!rtc) return false;
        const char* ips[]={"127.0.0.1"};
        sdp.resize(32768);
        if (tailrtc_handle_offer(rtc,offer.c_str(),ips,1,sdp.data(),sdp.size())!=0) return false;
        sdp.resize(std::strlen(sdp.c_str()));
        return true;
    }
    void start() {
        worker=std::jthread([this](std::stop_token stop){
            auto bytes=readFile(root/"frame.h264");
            tailrtc_video_frame_t frame{};
            frame.codec=TAILRTC_CODEC_H264;
            frame.is_keyframe=1;
            frame.data=reinterpret_cast<const uint8_t*>(bytes.data());
            frame.len=bytes.size();
            while(!stop.stop_requested()) {
                auto state=grant->state();
                if (!state || state->session!=id) break;
                frame.rtp_timestamp_90khz+=6000;
                tailrtc_send_video_frame_ex(rtc,&frame);
                Sleep(67);
            }
        });
    }
};

struct Fixture {
    HostState& state;
    files::path root;
    http::Server server;
    std::jthread worker;
    std::shared_ptr<Stream> stream;
    Fixture(HostState& s,files::path path):state(s),root(std::move(path)){}
    ~Fixture(){
        server.stop();
        if(worker.joinable()) worker.join();
        stream.reset();
    }
    bool start(){
        auto web=root/"Web";
        if(!files::is_regular_file(root/"frame.h264") || !files::is_regular_file(web/"codux.js"))return false;
        auto port=server.bind_to_any_port("127.0.0.1");
        if(port<=0) return false;
        server.set_pre_routing_handler([this](const Req& r,Res& res){
            if (r.remote_addr!="127.0.0.1" || !codux::authorize(state,r,res) || codux::transferPath(r.path)){
                replyError(res,"Unauthorized",403);
                return http::Server::HandlerResponse::Handled;
            }
            return http::Server::HandlerResponse::Unhandled;
        });
        server.Get("/",[web](const Req& r,Res& res){
            auto html=readFile(web/"index.html");
            auto p=html.find("__CODUX_ROOT__");
            if(p==html.npos)return replyError(res,"Missing test page");
            html.replace(p,14,"/codux/"+r.grant->id+"/");
            res.set_content(std::move(html),"text/html; charset=utf-8");
        });
        server.Get("/api/status",[](const Req&,Res& res){
            res.set_content(R"({"name":"Test chart","platform":"windows","accessibility":true,"screenRecording":true,"displayModes":false,"virtualDisplays":false,"codecs":["H264"],"displays":[{"id":"chart","name":"Test chart","primary":true,"width":320,"height":180,"pixelWidth":320,"pixelHeight":180,"refreshRate":15}],"sessions":[]})","application/json");
        });
        server.Post("/api/offer",[this](const Req& r,Res& res){
            auto doc=JsonDoc::parse(r.body);
            auto attempt=r.grant->offer();
            auto next=std::make_shared<Stream>(root,r.grant);
            std::string sdp;
            if(!doc.isObject()||!next->answer(doc.root().str("sdp"),sdp))return replyError(res,"Synthetic offer failed");
            std::lock_guard guard(state.mutex);
            if(!r.grant->commit(next->id,attempt))return replyError(res,"Closed",409);
            stream=next;
            stream->start();
            auto answer=MutJsonDoc::object();
            answer.root().set("sessionID",next->id).set("sdp",sdp);
            reply(res,answer);
        });
        server.Delete("/api/sessions/{session}",[this](const Req& r,Res& res){
            std::lock_guard lock(state.mutex);
            if(stream && r.segment==stream->id){r.grant->detach(r.segment);stream.reset();}
            host_detail::replyEmpty(res);
        });
        auto control=[this](const Req& r,Res& res){
            std::lock_guard lock(state.mutex);
            auto& g=*r.grant;
            auto state=g.state();
            std::string request;
            if(r.method=="POST"){
                auto data=JsonDoc::parse(r.body);
                auto command=data.root();
                request=command.str("requestId");
                if(!stream || command.str("launchId")!=g.id || command.str("sessionID")!=stream->id)
                    return replyError(res,"Invalid test control",409);
                state=g.control(stream->id,request,codux::parseEpoch(command.str("epoch")),
                    command.str("type")=="control.acquire",[&]{stream->input.release();});
            }
            if(!state)return replyError(res,"Closed",409);
            auto answer=MutJsonDoc::object();
            answer.root().set("type","control.state").set("requestId",request).set("launchId",g.id)
                .set("sessionID",state->session).set("controlling",state->controlling).set("epoch",uint64_t(state->epoch));
            reply(res,answer);
        };
        server.Get("/api/codux/control",control);
        server.Post("/api/codux/control",control);
        server.mount(web.wstring());
        worker=std::jthread([this]{server.listen_after_bind();});
        std::ofstream(root/"port")<<port;
        return true;
    }
};
}
