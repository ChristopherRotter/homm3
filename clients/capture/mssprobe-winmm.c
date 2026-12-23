/* WINMM.DLL for `mssprobe status ... wave` (E24 M6 T9; *provisional*; clients/capture/README.md,
   "The sound library alone"): a waveOut device whose buffers are done as real time passes (the
   performance counter), for the game's MSS32.DLL in its waveOut mode. Our own code, built by
   setup.sh with mingw-w64 beside the probe, never beside the game. It has every function
   MSS32.DLL imports from WINMM: the clock and waveOut work, the MIDI, mixer, auxiliary and MCI
   ones answer that there is no driver. Nothing is kept of the sound. */
#define _WINMM_ /* its functions defined here, not imported */
#include <windows.h>
#include <mmsystem.h>
#include <string.h>

#define EXPORT __declspec(dllexport)
#define QUEUE 256

static CRITICAL_SECTION lock;
static struct {
    LPWAVEHDR header;
    double done; /* when its last sample has played, ms */
} queue[QUEUE];
static int queued;
static double tail;
static DWORD bytes_a_second, open_flags;
static DWORD_PTR callback, instance;

typedef void(CALLBACK *wave_fn)(HWAVEOUT, UINT, DWORD_PTR, DWORD_PTR, DWORD_PTR);

static double ms(void)
{
    LARGE_INTEGER frequency, count;
    QueryPerformanceFrequency(&frequency);
    QueryPerformanceCounter(&count);
    return (double)count.QuadPart * 1000.0 / (double)frequency.QuadPart;
}

static DWORD WINAPI device(LPVOID unused)
{
    (void)unused;
    for (;;) {
        Sleep(1);
        EnterCriticalSection(&lock);
        while (queued && ms() >= queue[0].done) {
            LPWAVEHDR h = queue[0].header;
            queued--;
            memmove(queue, queue + 1, (size_t)queued * sizeof *queue);
            h->dwFlags = (h->dwFlags & ~(DWORD)WHDR_INQUEUE) | WHDR_DONE;
            if ((open_flags & CALLBACK_TYPEMASK) == CALLBACK_FUNCTION)
                ((wave_fn)callback)((HWAVEOUT)1, WOM_DONE, instance, (DWORD_PTR)h, 0);
        }
        LeaveCriticalSection(&lock);
    }
    return 0;
}

EXPORT DWORD WINAPI timeGetTime(void) { return (DWORD)ms(); }
EXPORT MMRESULT WINAPI timeBeginPeriod(UINT period) { return (void)period, 0; }

EXPORT MMRESULT WINAPI waveOutOpen(LPHWAVEOUT out, UINT id, LPCWAVEFORMATEX f, DWORD_PTR call,
                                   DWORD_PTR data, DWORD flags)
{
    (void)id;
    if (flags & WAVE_FORMAT_QUERY)
        return MMSYSERR_NOERROR;
    InitializeCriticalSection(&lock);
    bytes_a_second = f->nAvgBytesPerSec;
    callback = call;
    instance = data;
    open_flags = flags;
    *out = (HWAVEOUT)1;
    CloseHandle(CreateThread(NULL, 0, device, NULL, 0, NULL));
    return MMSYSERR_NOERROR;
}

EXPORT MMRESULT WINAPI waveOutWrite(HWAVEOUT out, LPWAVEHDR h, UINT size)
{
    double t = ms();
    (void)out;
    (void)size;
    EnterCriticalSection(&lock);
    if (queued == QUEUE) {
        LeaveCriticalSection(&lock);
        return MMSYSERR_NOMEM;
    }
    tail = (tail < t ? t : tail) + h->dwBufferLength * 1000.0 / bytes_a_second;
    queue[queued].header = h;
    queue[queued++].done = tail;
    h->dwFlags = (h->dwFlags & ~(DWORD)WHDR_DONE) | WHDR_INQUEUE;
    LeaveCriticalSection(&lock);
    return MMSYSERR_NOERROR;
}

EXPORT MMRESULT WINAPI waveOutPrepareHeader(HWAVEOUT out, LPWAVEHDR h, UINT size)
{
    (void)out;
    (void)size;
    h->dwFlags |= WHDR_PREPARED;
    return MMSYSERR_NOERROR;
}

EXPORT MMRESULT WINAPI waveOutUnprepareHeader(HWAVEOUT out, LPWAVEHDR h, UINT size)
{
    (void)out;
    (void)size;
    h->dwFlags &= ~(DWORD)WHDR_PREPARED;
    return MMSYSERR_NOERROR;
}

EXPORT MMRESULT WINAPI waveOutGetDevCapsA(UINT_PTR id, LPWAVEOUTCAPSA caps, UINT size)
{
    (void)id;
    memset(caps, 0, size);
    strcpy(caps->szPname, "mssprobe");
    caps->wChannels = 2;
    caps->dwFormats = 0xFFF;
    return MMSYSERR_NOERROR;
}

EXPORT MMRESULT WINAPI waveOutGetID(HWAVEOUT out, LPUINT id) { return (void)out, *id = 0, 0; }
EXPORT MMRESULT WINAPI waveOutClose(HWAVEOUT out) { return (void)out, 0; }
EXPORT MMRESULT WINAPI waveOutReset(HWAVEOUT out) { return (void)out, 0; }

/* No driver: the devices MSS32.DLL asks after and does not get. */
EXPORT UINT WINAPI auxGetNumDevs(void) { return 0; }
EXPORT UINT WINAPI mixerGetNumDevs(void) { return 0; }
#define NONE1(name, A)                                                                            \
    EXPORT MMRESULT WINAPI name(A a) { return (void)a, MMSYSERR_NODRIVER; }
#define NONE2(name, A, B)                                                                         \
    EXPORT MMRESULT WINAPI name(A a, B b) { return (void)a, (void)b, MMSYSERR_NODRIVER; }
#define NONE3(name, A, B, C)                                                                      \
    EXPORT MMRESULT WINAPI name(A a, B b, C c)                                                    \
    {                                                                                             \
        return (void)a, (void)b, (void)c, MMSYSERR_NODRIVER;                                      \
    }
#define NONE5(name, A, B, C, D, E)                                                                \
    EXPORT MMRESULT WINAPI name(A a, B b, C c, D d, E e)                                          \
    {                                                                                             \
        return (void)a, (void)b, (void)c, (void)d, (void)e, MMSYSERR_NODRIVER;                    \
    }
NONE1(midiOutClose, HMIDIOUT)
NONE1(midiOutReset, HMIDIOUT)
NONE1(mixerClose, HMIXER)
NONE2(midiOutShortMsg, HMIDIOUT, DWORD)
NONE2(auxGetVolume, UINT, LPDWORD)
NONE2(auxSetVolume, UINT, DWORD)
NONE3(midiOutLongMsg, HMIDIOUT, LPMIDIHDR, UINT)
NONE3(midiOutPrepareHeader, HMIDIOUT, LPMIDIHDR, UINT)
NONE3(midiOutUnprepareHeader, HMIDIOUT, LPMIDIHDR, UINT)
NONE3(auxGetDevCapsA, UINT_PTR, LPAUXCAPSA, UINT)
NONE3(mixerGetControlDetailsA, HMIXEROBJ, LPMIXERCONTROLDETAILS, DWORD)
NONE3(mixerSetControlDetails, HMIXEROBJ, LPMIXERCONTROLDETAILS, DWORD)
NONE3(mixerGetLineInfoA, HMIXEROBJ, LPMIXERLINEA, DWORD)
NONE3(mixerGetLineControlsA, HMIXEROBJ, LPMIXERLINECONTROLSA, DWORD)
NONE5(midiOutOpen, LPHMIDIOUT, UINT, DWORD_PTR, DWORD_PTR, DWORD)
NONE5(mixerOpen, LPHMIXER, UINT, DWORD_PTR, DWORD_PTR, DWORD)

EXPORT MCIERROR WINAPI mciSendCommandA(MCIDEVICEID id, UINT message, DWORD_PTR a, DWORD_PTR b)
{
    return (void)id, (void)message, (void)a, (void)b, MMSYSERR_NODRIVER;
}
