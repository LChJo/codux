// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include "CoduxEntry.h"
#include "SettingsStore.h"

namespace tv::codux {
inline bool closeLaunch(HostState& state,const std::string& id,const std::string& owner) {
    std::vector<std::shared_ptr<Session>> closing;
    std::shared_ptr<Grant> grant;
    {
        std::lock_guard lock(state.mutex);
        auto it=state.launches.find(id);
        if (it==state.launches.end()) return true;
        if (it->second->owner!=owner) return false;
        grant=it->second;
        state.launches.erase(it);
        grant->retire([&]{
            for(auto i=state.sessions.begin();i!=state.sessions.end();) {
                if (i->second.owner!=id) {++i;continue;}
                i->second.session->retireManaged();
                closing.push_back(std::move(i->second.session));
                i=state.sessions.erase(i);
            }
        });
    }
    // An offer already running on another worker can only destroy its own
    // provisional Session now. Wait for it before confirming closure.
    grant->drain();
    closing.clear();
    return true;
}

inline void closeAll(HostState& state) {
    for (;;) {
        std::string id,owner;
        {
            std::lock_guard lock(state.mutex);
            if (state.launches.empty()) return;
            auto grant=state.launches.begin()->second;
            id=grant->id;
            owner=grant->owner;
        }
        closeLaunch(state,id,owner);
    }
}

inline bool validId(const std::string& id) {
    if (id.size()!=36) return false;
    for(size_t i=0;i<id.size();++i) {
        if (i==8||i==13||i==18||i==23) { if(id[i]!='-') return false; }
        else if (!(id[i]>='a' && id[i]<='f') && !(id[i]>='0' && id[i]<='9')) return false;
    }
    return true;
}

// Only the private, inherited control pipe can call this function.
// No registration or administration endpoint is exposed over HTTP.
inline bool command(HostState& state,JsonVal cmd,const std::wstring& fixture={}) {
    auto id=cmd.str("launchId");
    auto owner=cmd.str("owner");
    auto action=cmd.str("type");
    if(!validId(id) || owner.empty()) return false;
    if (action=="close") return closeLaunch(state,id,owner);
    if (action!="open") return false;
    auto ticket=cmd.str("ticket");
    auto cookie=settings::generateLocalKey();
    if (!settings::isValidLocalKey(ticket) || cookie.empty()) return false;
    auto grant=std::make_shared<Desktop>(id,owner,std::move(ticket),std::move(cookie),fixture);
    std::lock_guard lock(state.mutex);
    return state.launches.emplace(id,std::move(grant)).second;
}
}
