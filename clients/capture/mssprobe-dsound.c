/* DSOUND.DLL for mssprobe.exe (E24 M6 T9; *provisional*; clients/capture/README.md, "The sound
   library alone"): vsound.h's stand-in DirectSound on the real clock (timeGetTime), so that the
   game's MSS32.DLL mixes into a device that plays in real time, in a sandbox without a sound
   card (ALSA's null sink plays faster). Our own code, built by setup.sh with mingw-w64 beside
   the probe, never beside the game. What the device plays of Miles' mixing buffer goes to
   played.pcm (44100 Hz, 16 bits, stereo), the calls to dsound.log. Added to vsound.h for Miles:
   the caps, the primary buffer (made without a format) and its format. */
#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "vsound.h"

static WAVEFORMATEX primary = {WAVE_FORMAT_PCM, 2, 22050, 88200, 4, 16, 0};

static DWORD real_clock(void) { return timeGetTime(); }

static HRESULT WINAPI get_format(IDirectSoundBuffer *self, LPWAVEFORMATEX f, DWORD n, LPDWORD w)
{
    (void)self;
    if (f)
        memcpy(f, &primary, n < sizeof primary ? n : sizeof primary);
    if (w)
        *w = sizeof primary;
    return DS_OK;
}

static HRESULT WINAPI set_format(IDirectSoundBuffer *self, LPCWAVEFORMATEX f)
{
    (void)self;
    memcpy(&primary, f, sizeof(PCMWAVEFORMAT));
    return DS_OK;
}

static HRESULT WINAPI get_caps(IDirectSound *self, LPDSCAPS caps)
{
    DWORD size = caps->dwSize;
    (void)self;
    memset(caps, 0, size);
    caps->dwSize = size;
    caps->dwFlags = DSCAPS_PRIMARYSTEREO | DSCAPS_PRIMARY16BIT | DSCAPS_SECONDARYSTEREO
                    | DSCAPS_SECONDARY16BIT;
    caps->dwMinSecondarySampleRate = 100;
    caps->dwMaxSecondarySampleRate = 100000;
    caps->dwPrimaryBuffers = 1;
    return DS_OK;
}

static HRESULT WINAPI create_buffer(IDirectSound *self, LPCDSBUFFERDESC given,
                                    LPDIRECTSOUNDBUFFER *out, LPUNKNOWN outer)
{
    DSBUFFERDESC d = *given;
    if (d.dwFlags & DSBCAPS_PRIMARYBUFFER) {
        d.lpwfxFormat = &primary;
        d.dwBufferBytes = 16384;
    }
    return vs_create(self, &d, out, outer);
}

__declspec(dllexport) HRESULT WINAPI DirectSoundCreate(LPCGUID device, LPDIRECTSOUND *out,
                                                       LPUNKNOWN outer)
{
    (void)device;
    (void)outer;
    vsound_now = real_clock;
    vsound_brief = 1;
    vsound_log = fopen("dsound.log", "w");
    vsound_played = fopen("played.pcm", "wb");
    if (vsound_played)
        setvbuf(vsound_played, NULL, _IONBF, 0); /* the probe reads it while we run */
    vsound_calls.CreateSoundBuffer = create_buffer;
    vsound_calls.GetCaps = get_caps;
    vbuffer_calls.GetFormat = get_format;
    vbuffer_calls.SetFormat = set_format;
    *out = (LPDIRECTSOUND)&vsound;
    return DS_OK;
}

__declspec(dllexport) HRESULT WINAPI DirectSoundEnumerateA(LPDSENUMCALLBACKA each, LPVOID context)
{
    each(NULL, "mssprobe", "", context);
    return DS_OK;
}
