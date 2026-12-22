// Exercises the production authorization and input fence without a desktop.
#include "CoduxGrant.h"
#include <cstdio>
#include <cstdlib>
#include <thread>
using namespace tv::codux;
#define CHECK(c) do { if (!(c)) { std::fprintf(stderr,"check failed at line %d\n", __LINE__); std::abort(); } } while(false)

int main() {
    Grant a("a", "first", "ticket-a", "cookie-a");
    Grant b("b", "next", "ticket-b", "cookie-b");
    auto eq=[](const auto& x,const auto& y){return x==y;};
    CHECK(!a.authenticate("","cookie-a",eq));
    CHECK(!a.authenticate("ticket-b","",eq));
    CHECK(a.authenticate("ticket-a","",eq));
    CHECK(!a.authenticate("ticket-a","",eq));
    CHECK(a.authenticate("","cookie-a",eq));
    CHECK(!b.authenticate("","cookie-a",eq));
    CHECK(b.authenticate("ticket-b","",eq));

    CHECK(!a.write(1,[]{}));
    Grant c("reconnect","device","ticket","cookie");
    CHECK(c.authenticate("ticket","",eq));
    CHECK(c.commit("old",c.offer()));
    bool cancelled=false;
    CHECK(c.track(1,[&]{cancelled=true;}));
    CHECK(c.commit("new",c.offer()));
    CHECK(cancelled && !c.write(1,[]{}));
    CHECK(c.write(2,[]{}));
    c.detach("old");
    CHECK(c.write(2,[]{}));
    c.detach("new");
    CHECK(!c.write(2,[]{}));
    CHECK(c.commit("next",c.offer()));
    CHECK(c.write(3,[]{}));
    auto slow=a.offer();
    auto fast=a.offer();
    CHECK(a.commit("session2",fast));
    CHECK(!a.commit("session1",slow));
    CHECK(b.commit("parallel",b.offer()));
    int inserted=0, released=0, pending=0, committed=0;
    uint8_t frame[]={'C','D','X',1,0,0,0,1,4};
    auto inject=[&](const uint8_t* p,size_t n){CHECK(n==1 && *p==4);++inserted;};
    CHECK(!a.input("session1",frame,sizeof(frame),inject));
    CHECK(!a.input("session2",frame+8,1,inject));
    CHECK(a.input("session2",frame,sizeof(frame),inject));
    CHECK(!a.write(0,[]{}));
    CHECK(a.write(1,[&]{++committed;}));
    auto job=a.track(1,[&]{++pending;});
    auto completed=a.track(1,[&]{++pending;});
    a.finish(completed);
    CHECK(job && completed);
    auto release=[&]{++released;};
    auto op=a.control("session2","r1",1,false,release);
    CHECK(op && !op->controlling && op->epoch==2 && pending==1 && released==1);
    CHECK(a.control("session2","r1",1,false,release) && released==1);
    CHECK(!a.control("session2","r1",1,true,release));
    CHECK(!a.control("session1","r2",2,true,release));
    CHECK(!a.input("session2",frame,sizeof(frame),inject));
    CHECK(!a.write(1,[&]{++committed;}));
    CHECK(!a.write(2,[&]{++committed;}));
    CHECK(!a.track(2,[]{}));
    auto acquire=a.control("session2","r2",2,true,release);
    CHECK(acquire && acquire->controlling && acquire->epoch==3);
    CHECK(!a.control("session2","late",2,true,release));
    CHECK(!a.input("session2",frame,sizeof(frame),inject));
    CHECK(!a.write(1,[&]{++committed;}));
    frame[7]=3;
    CHECK(a.input("session2",frame,sizeof(frame),inject));
    CHECK(a.write(3,[&]{++committed;}));
    CHECK(a.control("session2","r3",3,false,release));
    CHECK(a.control("session2","r2",2,true,release)->epoch==3);
    CHECK(!a.write(4,[]{}));
    auto candidate=a.offer();
    a.retire(release);
    a.retire(release);
    CHECK(released==3 && inserted==2 && committed==2 && pending==1);
    CHECK(!a.commit("stale",candidate));
    CHECK(!a.authenticate("","cookie-a",eq));
    CHECK(!a.control("session2","x",4,true,release));
    CHECK(b.write(1,[]{}));
    CHECK(!b.commit("other",0));
    CHECK(b.control("parallel","a",1,false,release));
    CHECK(b.commit("replacement",b.offer()));
    CHECK(!b.write(2,[]{}));
    CHECK(!b.control("replacement","b",2,true,release));
    CHECK(b.control("replacement","b",3,true,release));

    // A release waits until the currently authorized final commit finishes.
    std::atomic<bool> inside{false},finish{false};
    std::thread writer([&]{ CHECK(b.write(4,[&]{inside=true; while(!finish)std::this_thread::yield();})); });
    while(!inside)std::this_thread::yield();
    std::thread closer([&]{b.retire([&]{CHECK(finish);});});
    finish=true;
    writer.join();
    closer.join();
    CHECK(!b.write(4,[]{}));
    std::puts("managed_native_ok credential offer release acquire revoke staging stale-epoch parallel");
}
