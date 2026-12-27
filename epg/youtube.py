# SPDX-License-Identifier: GPL-3.0-only
"""Adds the scheduled and current YouTube lives of channels to a guide (Chat Master D-499).

    python3 epg/youtube.py <guide.xml> <@handle>=<xmltv id> ...

For each handle, yt-dlp lists the channel's lives (`/streams`); each one live now or coming
has its start (`release_timestamp`) and title read. A programme ends when the next one starts,
the last one 2 hours after its start; those starting more than 2 days ahead are left out. The
title loses a trailing date (` - 28/12/2026`). A channel that fails is written as a warning and
left out: the script always exits 0, so the guide of the other channels is still published.
"""

import re
import subprocess
import sys
import time
from datetime import datetime, timezone
from xml.sax.saxutils import escape, quoteattr

LISTED = 15
LAST = 2 * 3600
AHEAD = 2 * 86400
TIMEOUT = 60
DATE = re.compile(r"\s*[-|]\s*\d{1,2}/\d{1,2}/\d{4}\s*$")


def ytdlp(*args):
    """yt-dlp's printed lines for `args`."""
    done = subprocess.run(
        ["yt-dlp", "--quiet", "--no-warnings", *args],
        capture_output=True, text=True, timeout=TIMEOUT, check=True,
    )
    return [line for line in done.stdout.splitlines() if line]


def lives(handle):
    """(start, title) of the handle's lives on now or coming, by start."""
    listed = ytdlp("--flat-playlist", "-I", f"1:{LISTED}", "--print", "%(id)s|%(live_status)s",
                   f"https://www.youtube.com/{handle}/streams")
    found = []
    for line in listed:
        video, _, status = line.partition("|")
        if status not in ("is_live", "is_upcoming"):
            continue
        for read in ytdlp("--ignore-no-formats-error", "--skip-download", "--print",
                          "%(release_timestamp)s|%(title)s",
                          f"https://www.youtube.com/watch?v={video}"):
            start, _, title = read.partition("|")
            if start.isdigit():
                found.append((int(start), DATE.sub("", title)))
    return sorted(found)


def stamp(seconds):
    """XMLTV time, in UTC."""
    return datetime.fromtimestamp(seconds, timezone.utc).strftime("%Y%m%d%H%M%S +0000")


def programmes(xmltv_id, found, now):
    """The XMLTV lines of `found` for channel `xmltv_id`."""
    lines = []
    for index, (start, title) in enumerate(found):
        if start > now + AHEAD:
            break
        stop = found[index + 1][0] if index + 1 < len(found) else start + LAST
        lines.append(f'<programme start="{stamp(start)}" stop="{stamp(stop)}" '
                     f'channel={quoteattr(xmltv_id)}><title lang="pt">{escape(title)}</title>'
                     "</programme>")
    return lines


def main(path, pairs):
    """Adds each `@handle=xmltv id` of `pairs` to the guide at `path`."""
    added = []
    for pair in pairs:
        handle, _, xmltv_id = pair.partition("=")
        try:
            found = lives(handle)
        except (subprocess.SubprocessError, OSError) as error:
            print(f"youtube guide: warning: {handle}: {error}")
            continue
        lines = programmes(xmltv_id, found, int(time.time()))
        print(f"youtube guide: {handle}: {len(lines)} programmes")
        added.append(f'<channel id={quoteattr(xmltv_id)}><display-name>{escape(handle)}'
                     "</display-name></channel>")
        added.extend(lines)
    with open(path, encoding="utf-8") as file:
        guide = file.read()
    end = guide.rindex("</tv>")
    with open(path, "w", encoding="utf-8") as file:
        file.write(guide[:end] + "\n".join(added) + "\n" + guide[end:])


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2:])
