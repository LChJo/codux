// SPDX-License-Identifier: AGPL-3.0-only
// User-session host. It never configures Tailscale, installs a service,
// contacts the updater or starts an independent Direct listener.
#include <winsock2.h>
#include "CoduxPipe.h"
#include "WinFs.h"
#include <roapi.h>
#include <cstdio>
#include <iostream>
#include <thread>

namespace tv::codux {
constexpr uint16_t localPort=17583, securePort=8443;

bool configured(HostState& state,const std::string& origin) {
    auto current=readTailnet();
    if (!current.ok() || !current.net.authority.ends_with(":7443")) return false;
    current.net.authority.erase(current.net.authority.rfind(':'));
    current.net.authority+=":"+std::to_string(securePort);
    if (origin!="https://"+current.net.authority) return false;
    std::string raw,err;
    if (!tailscale(L"serve status --json",raw,err)) return false;
    auto doc=JsonDoc::parse(raw);
    if (!doc.isObject() || evaluateServeConfig(doc.root(),current.net.authority,securePort,localPort)
        !=ServeRouteState::AlreadyConfigured) return false;
    std::lock_guard lock(state.mutex);
    state.net=std::move(current.net);
    return true;
}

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
    auto origin=bind.root().str("origin");
    auto web=fs::join(executableDirectory(),L"Web");
    if (!fs::exists(fs::join(web,L"index.html")) || !fs::exists(fs::join(web,L"codux.js"))) return 2;
    HostState state;
    state.port=localPort;
    state.web=std::move(web);
    state.local=[](const Req&){return false;};
    state.available=[] {return displays();};
    if (!configured(state,origin)) {
        std::cout<<"codux.desktop.routeUnavailable"<<std::endl;
        return 3;
    }
    http::Server server;
    if (!server.wsaOk() || !server.bind_to_port("127.0.0.1",localPort)) {
        std::cout<<"codux.desktop.bindFailed"<<std::endl;
        return 4;
    }
    host_detail::registerTailnetAuth(server,state);
    host_detail::registerCommonRoutes(server,false,state);
    state.rtc.startHevcProbe();
    std::jthread worker([&]{server.listen_after_bind();});
    std::jthread housekeeping([&](std::stop_token stop){
        while(!stop.stop_requested()) {
            Sleep(400);
            maintain(state);
        }
    });
    std::cout<<"codux.desktop.ready.v1"<<std::endl;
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
