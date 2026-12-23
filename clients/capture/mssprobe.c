/* mssprobe.exe (E24 M6 T9; *provisional*; clients/capture/README.md, "The sound library alone"):
   runs the game's own MSS32.DLL (Miles 5.0e) under Wine as a black box, as binkprobe.exe and
   smackprobe.exe run the clips' DLLs. Built by setup.sh with mingw-w64; our own code. In the
   captures the game's Miles never tells how long a sample plays (xdd.dll's 6. answers for it):
   this asks the library itself, on a device that plays in real time (mssprobe-dsound.c, or
   mssprobe-winmm.c for Miles' waveOut mode). It calls only functions Heroes3.exe calls, in the
   order and with the settings of sound_digital_start 0x5997D0 (preferences 15, 33 = 1 and
   34 = 100; 44100 Hz, 16 bits, stereo), play_sample 0x59A210 and music_thread 0x59A840.

     mssprobe status <snd> <entry> [wave]
         What AIL_sample_status answers, as wait_for_sample 0x59A4C0 asks it: for a handle that
         never started, for the archive's entry played once from its start to its end (each
         change with its milliseconds), after AIL_end_sample, after AIL_stop_sample (the focus
         lost), and for a handle given to another start while it played. With `wave` preference
         15 is 1 (waveOut), where the game goes by itself when DirectSound does not open or
         names itself "Emulated" (0x599927); else 0.
     mssprobe music <mp3> <other mp3>
         Whether a track opened again goes on at its place: <mp3> for 6 s, its place kept and
         the stream closed as music_stop_fade 0x59B080 and music_thread do; <other mp3> for 2 s;
         <mp3> opened again, set at the place (0x59AAF7) and started (0x59AB2F) for 4 s; then
         <mp3> whole for 12 s. The device's output (played.pcm, mssprobe-dsound.c) is then
         searched: which moment of the whole track is heard 1 s and 2 s after the restart. */
#include <windows.h>
#include <mmsystem.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define RATE 44100

typedef void *HANDLE_M; /* a driver, a sample or a stream of Miles' */

/* Each function by its export's name, the arguments' bytes in it. */
#define MILES(X)                                                                                  \
    X(long, AIL_startup, 0, (void))                                                               \
    X(char *, AIL_last_error, 0, (void))                                                          \
    X(long, AIL_set_preference, 8, (DWORD, long))                                                 \
    X(long, AIL_get_preference, 4, (DWORD))                                                       \
    X(long, AIL_waveOutOpen, 16, (HANDLE_M *, void *, long, WAVEFORMATEX *))                      \
    X(void, AIL_digital_configuration, 16, (HANDLE_M, long *, long *, char *))                    \
    X(void, AIL_serve, 0, (void))                                                                 \
    X(HANDLE_M, AIL_allocate_sample_handle, 4, (HANDLE_M))                                        \
    X(void, AIL_init_sample, 4, (HANDLE_M))                                                       \
    X(long, AIL_set_sample_file, 12, (HANDLE_M, void *, long))                                    \
    X(void, AIL_set_sample_loop_count, 8, (HANDLE_M, long))                                       \
    X(void, AIL_set_sample_volume, 8, (HANDLE_M, long))                                           \
    X(void, AIL_start_sample, 4, (HANDLE_M))                                                      \
    X(void, AIL_stop_sample, 4, (HANDLE_M))                                                       \
    X(void, AIL_end_sample, 4, (HANDLE_M))                                                        \
    X(DWORD, AIL_sample_status, 4, (HANDLE_M))                                                    \
    X(HANDLE_M, AIL_open_stream, 12, (HANDLE_M, const char *, long))                              \
    X(void, AIL_close_stream, 4, (HANDLE_M))                                                      \
    X(void, AIL_set_stream_volume, 8, (HANDLE_M, long))                                           \
    X(void, AIL_set_stream_loop_count, 8, (HANDLE_M, long))                                       \
    X(long, AIL_service_stream, 8, (HANDLE_M, long))                                              \
    X(void, AIL_set_stream_position, 8, (HANDLE_M, long))                                         \
    X(long, AIL_stream_position, 4, (HANDLE_M))                                                   \
    X(void, AIL_start_stream, 4, (HANDLE_M))                                                      \
    X(void, AIL_pause_stream, 8, (HANDLE_M, long))

#define DECLARE(result, name, bytes, args)                                                        \
    typedef result(__stdcall *name##_fn) args;                                                    \
    static name##_fn name;
MILES(DECLARE)

static HANDLE_M driver;
static DWORD zero;

static void fail(const char *what, const char *why)
{
    printf("mssprobe: %s: %s\n", what, why);
    exit(1);
}

static DWORD now(void) { return timeGetTime() - zero; }

/* The library loaded and its driver opened as sound_digital_start does. */
static void start_miles(int wave)
{
    WAVEFORMATEX format = {WAVE_FORMAT_PCM, 2, RATE, RATE * 4, 4, 16, 0};
    char device[256] = "";
    long rate = 0, kind = 0;
    HMODULE miles = LoadLibraryA("MSS32.DLL");
    if (!miles)
        fail("MSS32.DLL", "not beside the probe");
#define FIND(result, name, bytes, args)                                                           \
    name = (name##_fn)(void *)GetProcAddress(miles, "_" #name "@" #bytes);                        \
    if (!name)                                                                                    \
        fail(#name, "not exported");
    MILES(FIND)
    timeBeginPeriod(1);
    AIL_startup();
    AIL_set_preference(15, wave);
    AIL_set_preference(33, 1);
    AIL_set_preference(34, 100);
    if (AIL_waveOutOpen(&driver, NULL, -1, &format) || !driver)
        fail("AIL_waveOutOpen", AIL_last_error());
    AIL_digital_configuration(driver, &rate, &kind, device);
    printf("device \"%s\", waveOut %ld\n", device, AIL_get_preference(15));
    zero = timeGetTime();
}

/* The WAV <name> (without its extension, any case) of the sound archive: a count, then records of
   48 bytes (the name in 40, the offset, the size). */
static void *archive_entry(const char *path, const char *name)
{
    FILE *f = fopen(path, "rb");
    DWORD count, i;
    if (!f || fread(&count, 4, 1, f) != 1)
        fail(path, "not read");
    for (i = 0; i < count; i++) {
        struct {
            char name[40];
            DWORD offset, size;
        } entry;
        void *wav;
        if (fseek(f, 4 + 48 * (long)i, SEEK_SET) || fread(&entry, sizeof entry, 1, f) != 1)
            break;
        if (_strnicmp(entry.name, name, sizeof entry.name))
            continue;
        wav = malloc(entry.size);
        if (!wav || fseek(f, (long)entry.offset, SEEK_SET)
            || fread(wav, 1, entry.size, f) != entry.size)
            break;
        fclose(f);
        return wav;
    }
    fail(name, "not in the archive");
    return NULL;
}

/* play_sample's calls on a handle. */
static void play(HANDLE_M sample, void *wav)
{
    AIL_init_sample(sample);
    AIL_set_sample_file(sample, wav, 0);
    AIL_set_sample_loop_count(sample, 1);
    AIL_set_sample_volume(sample, 100);
    AIL_start_sample(sample);
    AIL_serve();
}

/* The status at each change until the sample is done (2), at most 15 s. */
static void follow(const char *what, HANDLE_M sample)
{
    DWORD start = now(), last = AIL_sample_status(sample);
    printf("%s: %lu at 0 ms", what, last);
    while (last != 2 && now() - start < 15000) {
        DWORD status = AIL_sample_status(sample);
        if (status != last)
            printf(", %lu at %lu ms", status, now() - start);
        last = status;
        Sleep(1);
    }
    printf("\n");
}

static void status(const char *archive, const char *name, int wave)
{
    void *wav = archive_entry(archive, name);
    HANDLE_M sample, other;
    start_miles(wave);
    sample = AIL_allocate_sample_handle(driver);
    other = AIL_allocate_sample_handle(driver);
    printf("never started: %lu\n", AIL_sample_status(other));
    play(sample, wav);
    follow("played once", sample);
    play(sample, wav);
    Sleep(500);
    AIL_end_sample(sample);
    printf("after AIL_end_sample at 500 ms: %lu\n", AIL_sample_status(sample));
    play(sample, wav);
    Sleep(500);
    AIL_stop_sample(sample);
    printf("after AIL_stop_sample at 500 ms: %lu\n", AIL_sample_status(sample));
    AIL_end_sample(sample);
    play(sample, wav);
    Sleep(500);
    play(sample, wav);
    follow("the handle started again at 500 ms", sample);
}

/* music_thread's calls for a looping track: opened, set at its place when it has one, started
   (the fade in left out, so that the sound can be compared). */
static HANDLE_M open_track(const char *path, long place)
{
    HANDLE_M stream = AIL_open_stream(driver, path, 0);
    if (!stream)
        fail(path, AIL_last_error());
    AIL_set_stream_volume(stream, 127);
    AIL_set_stream_loop_count(stream, 0);
    AIL_service_stream(stream, 1);
    if (place)
        AIL_set_stream_position(stream, place);
    printf("%lu ms: %s started at %ld\n", now(), path, place);
    AIL_start_stream(stream);
    return stream;
}

/* The place kept and the stream closed, as the next track's request does. */
static long leave_track(HANDLE_M stream)
{
    long place = AIL_stream_position(stream);
    AIL_pause_stream(stream, 1);
    Sleep(500);
    AIL_close_stream(stream);
    return place;
}

/* The milliseconds after `whole` where the output is as at `at` (both ms of played.pcm): 100 ms
   of it, each sample within 2 (the decoder's rounding); -1 when nowhere. */
static long heard(const short *pcm, long frames, long at, long whole)
{
    const long n = RATE / 10;
    const short *want = pcm + 2 * (at * (RATE / 100) / 10);
    long from = whole * (RATE / 100) / 10, k, i;
    for (k = from; k + n <= frames; k++) {
        for (i = 0; i < 2 * n && abs(pcm[2 * k + i] - want[i]) <= 2; i++)
            ;
        if (i == 2 * n)
            return (k - from) * 10 / (RATE / 100);
    }
    return -1;
}

static void music(const char *track, const char *other)
{
    HANDLE_M stream;
    long place, again, whole, frames, after;
    short *pcm;
    FILE *f;
    start_miles(0);
    stream = open_track(track, 0);
    Sleep(6000);
    place = leave_track(stream);
    stream = open_track(other, 0);
    Sleep(2000);
    leave_track(stream);
    again = (long)now();
    stream = open_track(track, place);
    Sleep(4000);
    leave_track(stream);
    whole = (long)now();
    stream = open_track(track, 0);
    Sleep(12000);
    leave_track(stream);
    f = fopen("played.pcm", "rb");
    if (!f || fseek(f, 0, SEEK_END))
        fail("played.pcm", "not written: is DSOUND.DLL ours (WINEDLLOVERRIDES)?");
    frames = ftell(f) / 4;
    rewind(f);
    pcm = malloc((size_t)frames * 4);
    if (!pcm || fread(pcm, 4, (size_t)frames, f) != (size_t)frames)
        fail("played.pcm", "not read");
    for (after = 1000; after <= 2000; after += 1000) {
        long ms = heard(pcm, frames, again + after, whole);
        if (ms < 0)
            printf("%ld ms after the restart: nowhere in the track's first 12 s\n", after);
        else
            printf("%ld ms after the restart: the track at %ld ms\n", after, ms);
    }
}

int main(int argc, char **argv)
{
    setvbuf(stdout, NULL, _IONBF, 0);
    if (argc >= 4 && !strcmp(argv[1], "status"))
        status(argv[2], argv[3], argc > 4 && !strcmp(argv[4], "wave"));
    else if (argc == 4 && !strcmp(argv[1], "music"))
        music(argv[2], argv[3]);
    else
        fail("usage", "status <snd> <entry> [wave] | music <mp3> <other mp3>");
    ExitProcess(0); /* Miles' own threads still run */
}
