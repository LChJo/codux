// SPDX-License-Identifier: AGPL-3.0-only
#pragma once
#include "HostInternal.h"
#include "SettingsStore.h"
#include "I18n.h"
#include "WinFs.h"
#include <array>

namespace tv::codux {
// Keep incomplete bytes in a separate delete-on-close file, never in the
// user's destination. All use of the handle is serialized by the grant.
struct UploadStage {
    HANDLE handle=INVALID_HANDLE_VALUE;
    bool create() {
        auto name=settings::generateLocalKey();
        wchar_t dir[MAX_PATH+1]{};
        DWORD n=GetTempPathW(MAX_PATH+1,dir);
        if (name.empty() || !n || n>MAX_PATH) return false;
        auto path=std::wstring(dir)+L"codux-"+std::wstring(name.begin(),name.end())+L".part";
        handle=CreateFileW(path.c_str(),GENERIC_READ|GENERIC_WRITE|DELETE,0,nullptr,CREATE_NEW,
            FILE_ATTRIBUTE_TEMPORARY|FILE_FLAG_DELETE_ON_CLOSE|FILE_FLAG_SEQUENTIAL_SCAN,nullptr);
        return handle!=INVALID_HANDLE_VALUE;
    }
    void cancel() {
        if (handle!=INVALID_HANDLE_VALUE) CloseHandle(handle);
        handle=INVALID_HANDLE_VALUE;
    }
    ~UploadStage(){cancel();}
    static bool append(HANDLE file,const char* p,size_t n) {
        while(n) {
            DWORD written=0;
            if (!WriteFile(file,p,static_cast<DWORD>(std::min<size_t>(n,1u<<20)),&written,nullptr) || !written) return false;
            p+=written;
            n-=written;
        }
        return true;
    }
    bool copyTo(HANDLE target) {
        if (!SetFilePointerEx(handle,{},nullptr,FILE_BEGIN)) return false;
        std::array<char,65536> data;
        for (;;) {
            DWORD n=0;
            if (!ReadFile(handle,data.data(),DWORD(data.size()),&n,nullptr)) return false;
            if (!n) return true;
            if (!append(target,data.data(),n)) return false;
        }
    }
};

struct PendingJob {
    std::shared_ptr<Grant> grant;
    uint64_t id;
    ~PendingJob() {if(id) grant->finish(id);}
};

// The destination factory is TailRemote's existing protected file creation
// path, including path validation, conflict naming and folder-probe leases.
template<class Destination>
bool receiveUpload(const http::Request& r,http::Response& res,const http::ContentReader& reader,
                   Transfer& transfer, Transfer::UploadFile& upload,uint64_t& bytes,
                   Destination destination) {
    auto stage=std::make_shared<UploadStage>();
    if (!stage->create()) return false;
    PendingJob job{r.grant,r.grant->track(r.inputEpoch,[stage]{stage->cancel();})};
    if (!job.id) return false;
    bool ok=reader([&](const char* data,size_t n) {
        http::globalTransferPacer().pace(n,res.stopFlag);
        if (res.stopFlag && res.stopFlag->load(std::memory_order_relaxed)) return false;
        bool stored=false;
        return r.grant->write(r.inputEpoch,[&]{
            stored=UploadStage::append(stage->handle,data,n);
            if (stored) bytes+=n;
        }) && stored;
    });
    if (!ok) return false;
    bool committed=false;
    return r.grant->write(r.inputEpoch,[&]{
        if (res.stopFlag && res.stopFlag->load(std::memory_order_relaxed)) return;
        if (!destination()) return;
        committed=stage->copyTo(upload.handle);
        if (!committed) {
            FILE_DISPOSITION_INFO disp{TRUE};
            SetFileInformationByHandle(upload.handle,FileDispositionInfo,&disp,sizeof(disp));
        }
        CloseHandle(upload.handle);
        if(!upload.folderLeaseKey.empty()) transfer.releaseProbedFolderLease(upload.folderLeaseKey);
        stage->cancel();
    }) && committed;
}
}
