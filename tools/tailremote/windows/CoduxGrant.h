// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include <atomic>
#include <condition_variable>
#include <cstdint>
#include <functional>
#include <memory>
#include <mutex>
#include <optional>
#include <string>
#include <string_view>
#include <unordered_map>

namespace tv::codux {
struct ControlState {
    std::string session;
    uint32_t previous, epoch;
    bool controlling;
};

// One of these is created by the inherited Codux pipe for each launch.
// Lock order is HostState -> Grant -> Session input. Never hold a Grant
// mutex while reading the network, negotiating SDP or destroying a session.
class Grant {
    std::mutex mutex;
    std::condition_variable drained;
    size_t users = 0;
    bool live = true, controlling = true, connectedOnce = false;
    uint32_t epoch = 1;
    uint64_t negotiation = 0, nextJob = 0;
    std::string ticket, cookie, current;
    std::unordered_map<std::string,ControlState> replies;
    std::unordered_map<uint64_t,std::function<void()>> jobs;

    void cancelLocked() {
        for (auto& job:jobs) job.second();
        jobs.clear();
    }
    bool accepts(uint32_t value) const {
        return live && ticket.empty() && !current.empty() && controlling && epoch == value;
    }

public:
    const std::string id, owner;
    Grant(std::string launch, std::string key, std::string once, std::string sessionCookie)
      : ticket(std::move(once)),cookie(std::move(sessionCookie)),
        id(std::move(launch)),owner(std::move(key)) {}

    template<class Equal>
    bool authenticate(std::string_view once,std::string_view presented,Equal equal,
                      std::string* issued=nullptr) {
        std::lock_guard lock(mutex);
        if (!live || cookie.empty()) return false;
        if (!once.empty()) {
            if (ticket.empty() || !equal(once,ticket)) return false;
            ticket.clear();
            if (issued) *issued=cookie;
            return true;
        }
        return ticket.empty() && !presented.empty() && equal(presented,cookie);
    }

    uint64_t offer() {
        std::lock_guard lock(mutex);
        return live && ticket.empty() ? ++negotiation : 0;
    }
    bool commit(const std::string& session,uint64_t serial) {
        std::lock_guard lock(mutex);
        if (!live || session.empty() || !serial || serial!=negotiation) return false;
        // A new SDP commit also invalidates staged HTTP requests and queued
        // clipboard writes from the displaced stream. Keep view-only state.
        if (connectedOnce) {
            if (epoch==UINT32_MAX) return false;
            ++epoch;
            cancelLocked();
        }
        connectedOnce=true;
        ++negotiation;
        current=session;
        return true;
    }
    void detach(const std::string& session) {
        std::lock_guard lock(mutex);
        if (current==session) { current.clear(); cancelLocked(); }
    }
    std::optional<ControlState> state() {
        std::lock_guard lock(mutex);
        if (!live || !ticket.empty()) return {};
        return ControlState{current,epoch,epoch,controlling};
    }

    // The callback includes the final system-side write. Cancellation and
    // acknowledgement cannot overtake it.
    template<class Apply> bool write(uint32_t value,Apply apply) {
        std::lock_guard lock(mutex);
        if (!accepts(value)) return false;
        apply();
        return true;
    }
    template<class Apply>
    bool input(const std::string& session,const uint8_t* frame,size_t length,Apply apply) {
        if (length<=8 || frame[0]!='C' || frame[1]!='D' || frame[2]!='X' || frame[3]!=1) return false;
        const auto value = (uint32_t(frame[4])<<24)|(uint32_t(frame[5])<<16)|
                           (uint32_t(frame[6])<<8)|uint32_t(frame[7]);
        std::lock_guard lock(mutex);
        if (!accepts(value) || session.empty() || session!=current) return false;
        apply(frame+8,length-8);
        return true;
    }

    uint64_t track(uint32_t value, std::function<void()> cancel) {
        std::lock_guard lock(mutex);
        if (!accepts(value)) return 0;
        jobs.emplace(++nextJob,std::move(cancel));
        return nextJob;
    }
    void finish(uint64_t job) {
        std::lock_guard lock(mutex);
        jobs.erase(job);
    }

    template<class Release>
    std::optional<ControlState> control(const std::string& session,const std::string& request,
            uint32_t value,bool acquire, Release release) {
        std::lock_guard lock(mutex);
        if (!live || ticket.size() || session.empty() || session!=current || request.empty()) return {};
        auto old=replies.find(request);
        if (old!=replies.end()) {
            auto& r=old->second;
            if (r.session==session && r.previous==value && r.controlling==acquire) return r;
            return {};
        }
        if (value!=epoch || controlling==acquire || epoch==UINT32_MAX) return {};
        controlling=acquire;
        ++epoch;
        if (!acquire) {
            cancelLocked();
            release();
        }
        ControlState result{session,value,epoch,acquire};
        replies.emplace(request,result);
        return result;
    }
    template<class Release> void retire(Release release) {
        std::lock_guard lock(mutex);
        if (!live) return;
        live=false;
        controlling=false;
        ticket.clear();
        cookie.clear();
        current.clear();
        cancelLocked();
        release();
    }

    // Includes the lifetime of the final shared_ptr<Session> in a handler.
    struct Visit {
        Grant* grant;
        explicit Visit(Grant& g):grant(&g){
            std::lock_guard lock(g.mutex);
            if (g.live && g.ticket.empty()) ++g.users;
            else grant=nullptr;
        }
        Visit(const Visit&)=delete;
        ~Visit(){
            if (!grant) return;
            std::lock_guard lock(grant->mutex);
            if (!--grant->users) grant->drained.notify_all();
        }
        explicit operator bool() const {return grant!=nullptr;}
    };
    void drain() {
        std::unique_lock lock(mutex);
        drained.wait(lock,[&]{return users==0;});
    }
};
}
