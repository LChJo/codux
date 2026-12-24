// SPDX-License-Identifier: AGPL-3.0-only
// User-session LAN desktop host. It never configures Tailscale, installs a
// service, contacts the updater or starts an independent listener.
#include <winsock2.h>
#include "CoduxPipe.h"
#include "WinFs.h"
#include <roapi.h>
#include <cstdio>
#include <iostream>
#include <thread>

namespace tv::codux {
constexpr uint16_t lanPort=17583;

void maintain(HostState& state) {
    std::vector<std::shared_ptr<Session>> expired;
    std::lock_guard lock(state.mutex);
    for (auto i=state.sessions.begin();i!=state.sessions.end();) {
        auto& session=i->second.session;
        auto launch=state.launches.find(i->second.owner);
        if (launch==state.launches.end() || session->expired()) {
            if(launch!=state.launches.end()) launch->second->detach(i->first);
            session->retireManaged();
            expired.push_back(std::move(session));
            i=state.sessions.erase(i);
            continue;
        }
        auto& desktop=static_cast<Desktop&>(*launch->second);
        auto status=desktop.state();
        if (status && status->controlling) {
            uint32_t e=status->epoch;
            std::vector<uint8_t> packet;
            desktop.write(e,[&]{
                if(auto event=desktop.transfer.pollClipboard()) {
                    packet={'C','D','X',1,uint8_t(e>>24),uint8_t(e>>16),uint8_t(e>>8),uint8_t(e)};
                    packet.insert(packet.end(),event->begin(),event->end());
                }
            });
            // Do not call into SCTP while the input callback needs this grant.
            // The receiver validates the stamp again before using the data.
            if (!packet.empty()) session->sendBinary(packet);
        }
        ++i;
    }
}

int run() {
    for (auto stream:{STD_INPUT_HANDLE,STD_OUTPUT_HANDLE}) {
        HANDLE handle=GetStdHandle(stream);
        if (GetFileType(handle)!=FILE_TYPE_PIPE || !SetHandleInformation(handle,HANDLE_FLAG_INHERIT,0)) return 1;
    }
    std::string line;
    if (!std::getline(std::cin,line)) return 1;
    auto bind=JsonDoc::parse(line);
    if (!bind.isObject() || bind.root().str("type")!="codux.desktop.bind.v1") return 1;
    auto web=fs::join(executableDirectory(),L"Web");
    if (!fs::exists(fs::join(web,L"index.html")) || !fs::exists(fs::join(web,L"codux.js"))) return 2;
    auto interfaces=listDirectInterfaces();
    const std::string lanIp=interfaces.empty() ? std::string("127.0.0.1") : interfaces.front().address;
    const std::string bindAddress=interfaces.empty() ? std::string("127.0.0.1") : std::string("0.0.0.0");
    const std::string origin="http://"+lanIp+":"+std::to_string(lanPort);
    HostState state;
    state.port=lanPort;
    state.web=std::move(web);
    state.local=[](const Req&){return false;};
    state.available=[] {return displays();};
    state.net.ip=lanIp;
    http::Server server;
    if (!server.wsaOk() || !server.bind_to_port(bindAddress.c_str(),lanPort)) {
        std::cout<<"codux.desktop.bindFailed"<<std::endl;
        return 4;
    }
    registerLanAuth(server,state,lanIp);
    host_detail::registerCommonRoutes(server,false,state);
    state.rtc.startHevcProbe();
    std::jthread worker([&]{server.listen_after_bind();});
    std::jthread housekeeping([&](std::stop_token stop){
        while(!stop.stop_requested()) {
            Sleep(400);
            maintain(state);
        }
    });
    std::cout<<"codux.desktop.ready.v1 "<<origin<<std::endl;
    while (std::getline(std::cin,line)) {
        auto message=JsonDoc::parse(line);
        bool ok=message.isObject() && command(state,message.root());
        if (!(std::cout<<(ok?"ok":"rejected")<<std::endl)) break;
    }
    housekeeping.request_stop();
    closeAll(state);
    server.stop();
    return 0;
}
} // namespace tv::codux

int main(){
    SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    if (FAILED(RoInitialize(RO_INIT_MULTITHREADED))) return 1;
    int result=tv::codux::run();
    RoUninitialize();
    return result;
}
