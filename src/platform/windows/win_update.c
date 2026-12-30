/*
 * win_update.c
 *
 * Only installed copies update. Replace the application and console as a unit.
 */

#include "win_cli.h"
#include <bcrypt.h>
#include "win_http.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define INSTALLER "katie_win_setup_amd64.exe"
#define PORTABLE_ASSET "katie.exe"
#define KATIE_GITHUB_REPO L"/hackerjackL/katie"
#define KATIE_ATOMGIT_REPO L"/lhwLHWjackL/katie"
#define ARP L"Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\KaTie"

typedef struct {
    HWND owner;
    char tag[24], location[256];
    DWORD size, error;
    BYTE *image;
    HANDLE guard;
    wchar_t setup[MAX_PATH];
    LONG complete;
    bool automatic;
    bool portable;
    int source;
} update_job_t;

static update_job_t job;

static bool write_image(const wchar_t *path, const BYTE *image, DWORD size) {
    HANDLE f = CreateFileW(path, GENERIC_WRITE, 0, NULL, CREATE_NEW, FILE_ATTRIBUTE_NORMAL, NULL);
    if (f == INVALID_HANDLE_VALUE) return false;
    DWORD wrote;
    bool ok = WriteFile(f, image, size, &wrote, NULL) && wrote == size && FlushFileBuffers(f);
    CloseHandle(f);
    if (!ok) DeleteFileW(path);
    return ok;
}

/* The installer waits for the GUI process to release its lock. */
static bool launch(const wchar_t *exe, wchar_t *cmd, const wchar_t *dir, bool wait) {
    STARTUPINFOW si = { .cb = sizeof(si) };
    PROCESS_INFORMATION pi;
    if (!CreateProcessW(exe, cmd, NULL, NULL, FALSE, 0, NULL, dir, &si, &pi)) return false;
    CloseHandle(pi.hThread);
    DWORD code;
    bool ok = !wait || (WaitForSingleObject(pi.hProcess, 120000) == WAIT_OBJECT_0 &&
                       GetExitCodeProcess(pi.hProcess, &code) && !code);
    CloseHandle(pi.hProcess);
    return ok;
}

#define REG_CAP (MAX_PATH + 64)
static bool reg_text(HKEY key, const wchar_t *name, wchar_t out[REG_CAP]) {
    DWORD bytes = REG_CAP * sizeof(wchar_t);
    return RegGetValueW(key, NULL, name, RRF_RT_REG_SZ, NULL, out, &bytes) == ERROR_SUCCESS &&
           bytes == (lstrlenW(out) + 1) * sizeof(wchar_t);
}

/* The installed and extractable editions share an image. Never infer the
 * edition from the filename alone or from another copy's registration. */
static int installed(wchar_t dir[MAX_PATH]) {
    wchar_t app[MAX_PATH], path[MAX_PATH], value[REG_CAP];
    DWORD n = GetModuleFileNameW(NULL, app, MAX_PATH);
    if (!n || n >= MAX_PATH) return -1;
    wchar_t *leaf = wcsrchr(app, L'\\');
    if (!leaf) return 0;
    if (leaf - app >= MAX_PATH - 32) return -1;
    lstrcpynW(dir, app, (int)(leaf - app) + 1);
    if (lstrcmpiW(leaf + 1, L"katie.exe") && lstrcmpiW(leaf + 1, L"sniplite.exe")) return 0;
    wsprintfW(path, L"%s\\katie-uninstall.exe", dir);
    DWORD attr = GetFileAttributesW(path);
    int portable = attr == INVALID_FILE_ATTRIBUTES && GetLastError() == ERROR_FILE_NOT_FOUND ? 0 : -1;
    HKEY key;
    LONG rc = RegOpenKeyExW(HKEY_CURRENT_USER, ARP, 0, KEY_QUERY_VALUE | KEY_WOW64_64KEY, &key);
    if (rc != ERROR_SUCCESS) return rc == ERROR_FILE_NOT_FOUND ? portable : -1;
    int result = -1;
    if (reg_text(key, L"InstallLocation", value)) {
        if (lstrcmpiW(value, dir)) result = portable;
        else if (leaf - app > 3 && leaf - app < 200 && dir[1] == L':' && dir[2] == L'\\' &&
                 !(attr & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT)) &&
                 !(GetFileAttributesW(dir) & FILE_ATTRIBUTE_REPARSE_POINT) &&
                 !(GetFileAttributesW(app) & FILE_ATTRIBUTE_REPARSE_POINT) &&
                 reg_text(key, L"DisplayIcon", value) && !lstrcmpiW(value, app)) {
            /* Upgrades from 1.x keep their per-installation GUID. */
            wchar_t expected[REG_CAP];
            int len = wsprintfW(expected, L"\"%s\"", path);
            if (reg_text(key, L"Instance", value) && lstrlenW(value) == 38)
                wsprintfW(expected + len, L" /INSTANCE=%s", value);
            if (reg_text(key, L"UninstallString", value) && !lstrcmpiW(value, expected)) result = 1;
        }
    }
    RegCloseKey(key);
    return result;
}

/* Verify the on-disk bytes under the same read lock held through process
 * creation. The downloaded image already passed the release SHA-256 check. */
static bool stage(update_job_t *j) {
    DWORD n = GetTempPathW(MAX_PATH, j->setup);
    if (!n || n >= MAX_PATH - 32) return false;
    wsprintfW(j->setup + n, L"sniplite.%08x%08x.exe", GetCurrentProcessId(), GetTickCount());
    if (!write_image(j->setup, j->image, j->size)) return false;
    HANDLE f = CreateFileW(j->setup, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_FLAG_OPEN_REPARSE_POINT, NULL);
    if (f == INVALID_HANDLE_VALUE) return false;
    LARGE_INTEGER size;
    bool ok = GetFileSizeEx(f, &size) && size.QuadPart == j->size;
    BYTE bytes[4096];
    for (DWORD pos = 0; ok && pos < j->size; pos += sizeof(bytes)) {
        DWORD chunk = min(sizeof(bytes), j->size - pos), read;
        ok = ReadFile(f, bytes, chunk, &read, NULL) && read == chunk && !memcmp(bytes, j->image + pos, chunk);
    }
    if (ok) {
        j->guard = f;
        return true;
    }
    CloseHandle(f);
    DeleteFileW(j->setup);
    return false;
}

static bool stage_portable(update_job_t *j, const wchar_t *dir) {
    if (lstrlenW(dir) + 64 >= MAX_PATH) return false;
    wsprintfW(j->setup, L"%skatie.%08x%08x.update.exe", dir, GetCurrentProcessId(), GetTickCount());
    return write_image(j->setup, j->image, j->size);
}

static DWORD download(HINTERNET session, update_job_t *j) {
    wchar_t path[256], tag[24], dir[MAX_PATH];
    int mode = installed(dir);
    if (mode < 0) return SNIP_UPDATE_INSTALL_ERROR;
    j->portable = mode == 0;
    const char *asset = j->portable ? PORTABLE_ASSET : INSTALLER;
    if (!win_wide(j->tag, tag, 24)) return SNIP_UPDATE_INVALID;
    DWORD n = 0;
    BYTE expected[32], actual[32];
    BYTE *json = malloc(256 * 1024);
    if (!json) return SNIP_UPDATE_INSTALL_ERROR;
    bool ok;
    if (j->source == 2) {
        wsprintfW(path, L"/api/v5/repos/lhwLHWjackL/katie/releases/tags/%s", tag);
        ok = win_http_get(session, L"api.atomgit.com", path, json, 256 * 1024, &n, NULL, (win_transfer_t){0});
    } else {
        wsprintfW(path, L"/repos/hackerjackL/katie/releases/tags/%s", tag);
        ok = win_http_get(session, L"api.github.com", path, json, 256 * 1024, &n, NULL, (win_transfer_t){0});
    }
    if (ok) j->size = snip_update_asset(json, n, j->tag, asset, expected);
    free(json);
    if (!ok) return SNIP_UPDATE_NETWORK;
    if (!j->size) return SNIP_UPDATE_INVALID;

    const wchar_t *host;
    if (j->source == 2) {
        wsprintfW(path, L"/lhwLHWjackL/katie/releases/download/%s/%S", tag, asset);
        host = L"atomgit.com";
    } else {
        wsprintfW(path, L"/hackerjackL/katie/releases/download/%s/%S", tag, asset);
        host = L"github.com";
    }
    win_transfer_t progress = {j->owner, SNIP_DOWNLOAD_UPDATE, j->size};
    j->image = malloc(j->size);
    if (!j->image || !win_http_get(session, host, path, j->image, j->size, &n, NULL, progress)) return SNIP_UPDATE_NETWORK;
    if (n != j->size || memcmp(j->image, "MZ", 2) ||
        BCryptHash(BCRYPT_SHA256_ALG_HANDLE, NULL, 0, j->image, n, actual, sizeof(actual)) ||
        memcmp(expected, actual, sizeof(actual))) return SNIP_UPDATE_INVALID;
    if (j->portable) return stage_portable(j, dir) ? 0 : SNIP_UPDATE_INSTALL_ERROR;
    if (!stage(j)) return SNIP_UPDATE_INSTALL_ERROR;
    return 0;
}

static bool location_ok(const char *location) {
    char tag[24];
    uint32_t status = snip_update_check(location, tag);
    return status == SNIP_UPDATE_AVAILABLE || status == SNIP_UPDATE_LATEST;
}

/* source: 0 asks GitHub first and falls back to AtomGit, 1 uses GitHub only,
 * 2 uses AtomGit only. An explicit source wins over the test environment. */
static void transfer(update_job_t *j, int source) {
    HINTERNET session = WinHttpOpen(L"katie", WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, NULL, NULL, 0);
    j->error = SNIP_UPDATE_NETWORK;
    if (!session) return;
    WinHttpSetTimeouts(session, 8000, 8000, 15000, 15000);
    if (*j->tag) {
        j->error = download(session, j);
        WinHttpCloseHandle(session);
        return;
    }

    j->source = 0;
    j->location[0] = 0;
    char force_atomgit[8];
    DWORD forced = GetEnvironmentVariableA("KATIE_UPDATE_FORCE_ATOMGIT", force_atomgit, sizeof(force_atomgit));
    if (!source && forced && force_atomgit[0] == '1') source = 2;
    bool try_github = source != 2;
    bool github = try_github && win_http_get(session, L"github.com", L"/hackerjackL/katie/releases/latest", NULL, 0, NULL, j->location, (win_transfer_t){0});
    if (github && location_ok(j->location)) {
        j->source = 1;
        j->error = 0;
    } else if (source != 1) {
        BYTE *json = malloc(128 * 1024);
        DWORD n = 0;
        if (json && win_http_get(session, L"api.atomgit.com", L"/api/v5/repos/lhwLHWjackL/katie/releases/latest",
                                 json, 128 * 1024, &n, NULL, (win_transfer_t){0})) {
            char tag[24];
            if (snip_update_latest_tag(json, n, tag)) {
                snprintf(j->location, sizeof(j->location), "https://atomgit.com/lhwLHWjackL/katie/releases/tag/%s", tag);
                if (location_ok(j->location)) {
                    j->source = 2;
                    j->error = 0;
                }
            }
        }
        free(json);
    }
    WinHttpCloseHandle(session);
}

static DWORD WINAPI worker(void *arg) {
    update_job_t *j = arg;
    transfer(j, 0);
    HWND owner = j->owner;
    InterlockedExchange(&j->complete, 1);
    PostMessageW(owner, WM_UPDATE_READY, 0, 0);
    return 0;
}

static bool busy(win_context_t *win) {
    return win->pin_count || win_ocr_visible() || win->ocr_downloading || win->ocr_job || snip_core_is_capturing() || win_record_state() || win_long_active();
}

static bool install_update(bool wait) {
    wchar_t dir[MAX_PATH];
    if (!job.guard || installed(dir) != 1) return false;
    wchar_t cmd[MAX_PATH * 2 + 48];
    // The console waits for setup. Only the GUI asks setup to wait for
    // its parent process, which releases the mutex as it shuts down.
    int n = wsprintfW(cmd, L"\"%s\" /update \"/D=%s\"", job.setup, dir);
    if (!wait) wsprintfW(cmd+n, L" /parent=%u", GetCurrentProcessId());
    return launch(job.setup, cmd, dir, wait);
}

static bool install_portable(void) {
    wchar_t target[MAX_PATH], old[MAX_PATH], cmd[MAX_PATH * 2 + 128];
    DWORD n = GetModuleFileNameW(NULL, target, MAX_PATH);
    if (!n || n >= MAX_PATH) return false;
    wsprintfW(old, L"%s.old", target);
    DeleteFileW(old);
    if (!MoveFileExW(target, old, MOVEFILE_REPLACE_EXISTING)) return false;
    if (!MoveFileExW(job.setup, target, MOVEFILE_REPLACE_EXISTING)) {
        MoveFileExW(old, target, MOVEFILE_REPLACE_EXISTING);
        return false;
    }
    wsprintfW(cmd, L"cmd.exe /c ping -n 2 127.0.0.1 >nul & del /f /q \"%s\" >nul 2>&1 & start \"\" \"%s\"", old, target);
    STARTUPINFOW si = { .cb = sizeof(si) };
    PROCESS_INFORMATION pi;
    if (CreateProcessW(NULL, cmd, NULL, NULL, FALSE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi)) {
        CloseHandle(pi.hThread);
        CloseHandle(pi.hProcess);
    }
    return true;
}

static void cleanup(void) {
    if (job.guard) {
        CloseHandle(job.guard);
        job.guard = NULL;
        if (job.error || !job.owner) DeleteFileW(job.setup);
    }
    if (job.portable && job.setup[0] && job.error) DeleteFileW(job.setup);
    free(job.image);
    job.image = NULL;
}

/* The console checks or installs without starting a daemon. Installed copies
 * hand off to setup; portable copies replace katie.exe in place. */
DWORD win_update_cli(bool install, int source, char tag[24], bool *done) {
    wchar_t dir[MAX_PATH];
    int setup = installed(dir);
    if (setup < 0) return SNIP_UPDATE_INSTALL_ERROR;
    transfer(&job, source);
    if (job.error) return job.error;
    DWORD state = snip_update_check(job.location, tag);
    if (install && state == SNIP_UPDATE_AVAILABLE) {
        memcpy(job.tag, tag, sizeof(job.tag));
        transfer(&job, source);
        if (!job.error && (job.portable ? job.setup[0] : job.guard != NULL))
            *done = job.portable ? install_portable() : install_update(true);
        cleanup();
        if (!*done) return SNIP_UPDATE_INSTALL_ERROR;
    }
    return state;
}

void win_update_start(win_context_t *win, win_update_request_t request) {
    bool install = request == WIN_UPDATE_INSTALL;
    if (!snip_update_begin(install, job.tag)) return;
    if (install && busy(win)) {
        snip_update_end(SNIP_UPDATE_BUSY, NULL);
    } else {
        job.automatic = request == WIN_UPDATE_AUTO;
        job.owner = win->daemon_hwnd;
        HANDLE thread = CreateThread(NULL, 0, worker, &job, 0, NULL);
        if (thread) CloseHandle(thread);
        else snip_update_end(SNIP_UPDATE_NETWORK, NULL);
    }
    if (win->prefs_hwnd) InvalidateRect(win->prefs_hwnd, NULL, FALSE);
}

void win_update_finish(win_context_t *win) {
    if (!InterlockedExchange(&job.complete, 0)) return;
    if (!job.error && *job.tag) {
        if (busy(win)) job.error = SNIP_UPDATE_BUSY;
        else if (!(job.portable ? install_portable() : install_update(false))) job.error = SNIP_UPDATE_INSTALL_ERROR;
        else PostQuitMessage(0);
    }
    cleanup();
    DWORD status = snip_update_end(job.error, job.error || *job.tag ? NULL : job.location);
    if (job.automatic && status == SNIP_UPDATE_AVAILABLE && snip_update_auto())
        win_tray_update(snip_update_available_tag());
    if (win->prefs_hwnd) InvalidateRect(win->prefs_hwnd, NULL, FALSE);
}
