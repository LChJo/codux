// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include "HostInternal.h"
#include <charconv>

namespace tv::codux {
using host_detail::Req;
using host_detail::Res;
using host_detail::HostState;

struct Desktop : Grant {
    Desktop(std::string id,std::string key,std::string ticket,std::string cookie,std::wstring fixture={})
      : Grant(std::move(id),std::move(key),std::move(ticket),std::move(cookie)),transfer(fixture) {}
    Transfer transfer;
};

inline std::string cookieValue(const std::string& cookies) {
    constexpr std::string_view prefix="__Secure-codux=";
    std::string_view rest=cookies;
    std::string result;
    while (!rest.empty()) {
        auto end=rest.find(';');
        auto field=rest.substr(0,end);
        while (field.starts_with(' ')) field.remove_prefix(1);
        if (field.starts_with(prefix)) {
            if (!result.empty()) return {};
            result=field.substr(prefix.size());
        }
        if (end==rest.npos) break;
        rest.remove_prefix(end+1);
    }
    return result;
}

inline uint32_t parseEpoch(const std::string& raw) {
    uint32_t value=0;
    auto end=raw.data()+raw.size();
    auto parsed=std::from_chars(raw.data(),end,value);
    if (parsed.ec!=std::errc{} || parsed.ptr!=end) return 0;
    return value;
}

inline bool transferPath(std::string_view path) {
    return path=="/api/drop-target" || path=="/api/clipboard" ||
           path=="/api/files/upload" || path=="/api/files/download";
}

// Called *after* the upstream system-tailscaled, tailnet IP, Host, Origin,
// and Funnel checks. An upstream Tailscale login alone never authorizes us.
inline bool authorize(HostState& state,const Req& r,Res& res) {
    constexpr std::string_view prefix="/codux/";
    if (!r.path.starts_with(prefix)) return false;
    auto pos=r.path.find('/',prefix.size());
    if (pos==r.path.npos) return false;
    auto id=r.path.substr(prefix.size(),pos-prefix.size());
    auto root=r.path.substr(0,pos+1);
    {
        std::lock_guard lock(state.mutex);
        auto it=state.launches.find(id);
        if (it==state.launches.end()) return false;
        r.grant=it->second;
    }
    r.path.erase(0,pos);
    if (r.path.find("..")!=r.path.npos || r.path.find('\\')!=r.path.npos) return false;
    std::string once,issued;
    if (r.has_header("Authorization")) {
        constexpr std::string_view scheme="Bearer ";
        auto h=r.get_header_value("Authorization");
        if (r.method!="GET" || r.path!="/" || !h.starts_with(scheme)) return false;
        once=h.substr(scheme.size());
        if (once.empty()) return false;
    }
    if (!r.grant->authenticate(once,cookieValue(r.get_header_value("Cookie")),constantTimeEqual,&issued)) return false;
    if (!issued.empty()) {
        res.set_header("Set-Cookie","__Secure-codux="+issued+"; Path="+root+"; Secure; HttpOnly; SameSite=Strict");
    }
    res.set_header("Cache-Control","no-store");
    res.set_header("Referrer-Policy","no-referrer");
    res.set_header("X-Frame-Options","DENY");
    res.set_header("X-Content-Type-Options","nosniff");
    res.set_header("Cross-Origin-Resource-Policy","same-origin");

    // No updater, unlock helper, driver installation or host administration
    // routes are part of the interactive-session executable.
    if (transferPath(r.path)) {
        r.inputEpoch=parseEpoch(r.path=="/api/files/download"
            ? r.get_param_value("epoch") : r.get_header_value("X-Codux-Epoch"));
        return r.grant->write(r.inputEpoch,[]{});
    }
    if (!r.path.starts_with("/api/")) return r.method=="GET" || r.method=="HEAD";
    return r.path=="/api/device" || r.path=="/api/status" ||
        r.path=="/api/codux/control" || r.path=="/api/offer" ||
        r.path.starts_with("/api/sessions/") ||
        (r.method=="GET" && r.path.starts_with("/api/displays/"));
}

inline void controlRoutes(http::Server& srv, HostState& state) {
    auto control=[&state](const Req& r, Res& res) {
        auto& grant=*r.grant;
        std::optional<ControlState> result;
        std::string request;
        if (r.method=="GET") result=grant.state();
        else {
            auto body=host_detail::parseBody(r.body);
            if (!body || !body.root().isObject()) return host_detail::replyError(res,"Invalid control request");
            auto args=body.root();
            auto action=args.str("type");
            request=args.str("requestId");
            auto session=args.str("sessionID");
            if ((action!="control.acquire" && action!="control.release") || args.str("launchId")!=grant.id)
                return host_detail::replyError(res,"Invalid control target",403);
            std::lock_guard lock(state.mutex);
            auto it=state.sessions.find(session);
            if (it!=state.sessions.end() && it->second.owner==grant.id) {
                result=grant.control(session,request,parseEpoch(args.str("epoch")),action=="control.acquire",
                    [&]{it->second.session->releaseManagedInput();});
            }
        }
        if (!result) return host_detail::replyError(res,"Control request out of date",409);
        auto doc=MutJsonDoc::object();
        doc.root().set("type","control.state").set("launchId",grant.id).set("sessionID",result->session)
            .set("requestId",request).set("epoch",uint64_t(result->epoch)).set("controlling",result->controlling);
        host_detail::reply(res,doc);
    };
    srv.Get("/api/codux/control",control);
    srv.Post("/api/codux/control",control);
}
}
