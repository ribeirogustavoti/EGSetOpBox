# Widevine test (Chat Master D-352, step 2)

Plays the public `Sintel with Widevine` demo through Google's unmodified Widevine module and serves the
result to mpv on `127.0.0.1`. It is a test, not part of `egsob`, and stays on this branch.

- Google's module is **not** here (Chat Master D-350): the first argument is the path of a copy downloaded from Google.
- Keys stay inside the module; nothing decrypted is written to disk.
- Video frames that the module refuses are left out.
- `vendor/` holds Chromium's public interface headers (BSD licence, `chromium.googlesource.com/chromium/cdm`).

```sh
wvtest <libwidevinecdm.so> <licence URL> <port> <video.mp4 URL> <audio.mp4 URL>
mpv http://127.0.0.1:<port>/0 --audio-file=http://127.0.0.1:<port>/1
```
