#!/usr/bin/env python3
"""
convert_movies.py - convert Brute Force's Bink movies to JPEG frames and stereo sound.

  python tools/convert_movies.py                 # all 40 not converted yet
  python tools/convert_movies.py mb03 M02_CS1    # just these
  python tools/convert_movies.py --force mb03    # convert again

Reads Brute Force/data/movies/*.bik (the 30 fps NTSC set) and writes
decompiled/movies/<name>/0001.jpg ... plus audio.wav:
  * menuBack: 15 fps, no sound;
  * credits, end-mission: 30 fps, track 0 to stereo;
  * the rest: 30 fps, tracks 0, 1, 2 and 3 (English) mixed to stereo as
    viewer/docs/menu.md "Starting up" says.

A folder is named as common/campaign-bf.xmb names the movie (mb03, M01_CS2,
hawk_intro_final, ...), not as the disc's file is capitalised; the campaign list
comes from decompiled/xml/common/campaign-bf.xml, so run
python tools/build_decompiled.py first. Other movies keep the disc's name.

Needs ffmpeg 4.4 or later (for amix's normalize): --ffmpeg, BF_FFMPEG, ffmpeg on
PATH, then imageio-ffmpeg's ffmpeg if that package is installed.

Each movie is made in a hidden .<name>.part folder and renamed to <name> when
complete; a stopped run may leave that .part folder, which the next run replaces.
A complete folder (the Bink header's frames at the output rate, and audio.wav if
the movie has sound) is skipped unless --force. Run from anywhere.
"""
import argparse
import concurrent.futures
import os
import shutil
import struct
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / 'Brute Force'
MOVIES = GAME / 'data' / 'movies'
OUT = ROOT / 'decompiled' / 'movies'
CAMPAIGN = ROOT / 'decompiled' / 'xml' / 'common' / 'campaign-bf.xml'

# viewer/docs/menu.md "Starting up": track 0 front, 3 centre (English), 1 low, 2 rear.
MIX = ('[0:i:0]aresample=44100,aformat=channel_layouts=stereo[f];'
       '[0:i:3]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[c];'
       '[0:i:1]aresample=44100,aformat=channel_layouts=stereo,volume=0.5[e];'
       '[0:i:2]aresample=44100,aformat=channel_layouts=stereo,volume=0.707[s];'
       '[f][c][e][s]amix=inputs=4:normalize=0,alimiter=limit=0.95:level=0[out]')

# The two movies with only track 0 (leads.md §3.5) and the silent menu background.
SINGLE_TRACK = {'credits', 'end-mission'}
SILENT = {'menuback'}


def campaign_names():
    """Map each lower-case movie stem in the campaign list to the list's own spelling."""
    if not CAMPAIGN.exists():
        raise SystemExit(f'{CAMPAIGN} not found: run python tools/build_decompiled.py first')
    names = {}
    root = ET.parse(CAMPAIGN).getroot()
    for el in root.iter():
        file = el.attrib.get('bink-file')
        if not file:
            continue
        stem = file[:-4] if file.lower().endswith('.bik') else file
        names[stem.lower()] = stem
    return names


def find_ffmpeg(given):
    """The ffmpeg to run: --ffmpeg, BF_FFMPEG, PATH, then imageio-ffmpeg's."""
    candidates = []
    if given:
        candidates.append(given)
    env = os.environ.get('BF_FFMPEG')
    if env:
        candidates.append(env)
    on_path = shutil.which('ffmpeg')
    if on_path:
        candidates.append(on_path)
    for path in candidates:
        if Path(path).is_file():
            return path
    try:
        import imageio_ffmpeg
        path = imageio_ffmpeg.get_ffmpeg_exe()
        if path and Path(path).is_file():
            return path
    except Exception:
        pass
    if candidates:
        raise SystemExit(f'ffmpeg not found at: {", ".join(candidates)}')
    raise SystemExit('ffmpeg not found: set BF_FFMPEG=<ffmpeg path> or put ffmpeg on PATH')


def recipe(source):
    """Frames per second, JPEG quality and sound recipe for a source .bik."""
    low = source.stem.lower()
    if low in SILENT:
        return 15, 4, None
    if low in SINGLE_TRACK:
        return 30, 5, 'track0'
    return 30, 5, 'mix'


def expected_frames(source, fps):
    """The number of JPEGs fps=<fps> makes of a Bink 1 movie (its header's frames, fps and rate)."""
    with open(source, 'rb') as f:
        b = f.read(44)
    if len(b) < 44 or b[:3] != b'BIK':
        raise ValueError(f'{source} is not a Bink 1 movie')
    _, frames, _, _, _, _, num, den, _, _ = struct.unpack_from('<10I', b, 4)
    if not num or not den:
        raise ValueError(f'{source} has no frame rate in its header')
    return max(1, round(frames * fps * den / num))


def complete(folder, expected, audio):
    """Whether a folder has exactly the expected JPEG frames and, if sound, its audio.wav."""
    if not folder.is_dir():
        return False
    if sum(1 for _ in folder.glob('*.jpg')) != expected:
        return False
    if audio and not ((folder / 'audio.wav').is_file() and (folder / 'audio.wav').stat().st_size > 0):
        return False
    return True


def convert_one(ffmpeg, source, name, force):
    """Convert one movie into OUT/name; returns (status, frames, bytes, seconds, error)."""
    fps, quality, audio = recipe(source)
    try:
        expected = expected_frames(source, fps)
    except ValueError as e:
        return 'failed', 0, 0, 0.0, str(e)
    out = OUT / name
    if not force and complete(out, expected, audio):
        return 'skipped', 0, 0, 0.0, None
    temp = OUT / f'.{name}.part'
    if temp.exists():
        shutil.rmtree(temp)
    temp.mkdir(parents=True)
    started = time.time()
    cmd = [ffmpeg, '-hide_banner', '-loglevel', 'error', '-nostdin', '-y', '-i', str(source),
           '-map', '0:v:0', '-vf', f'fps={fps}', '-q:v', str(quality), str(temp / '%04d.jpg')]
    if audio == 'mix':
        cmd += ['-filter_complex', MIX, '-map', '[out]', '-ac', '2', '-ar', '44100',
                str(temp / 'audio.wav')]
    elif audio == 'track0':
        cmd += ['-filter_complex', '[0:a:0]aresample=44100,aformat=channel_layouts=stereo[out]',
                '-map', '[out]', '-ac', '2', '-ar', '44100', str(temp / 'audio.wav')]
    try:
        run = subprocess.run(cmd, capture_output=True, text=True)
    except OSError as e:
        shutil.rmtree(temp, ignore_errors=True)
        return 'failed', 0, 0, time.time() - started, str(e)
    if run.returncode != 0 or not complete(temp, expected, audio):
        detail = (run.stderr or '').strip() or f'ffmpeg exit {run.returncode}'
        if run.returncode == 0:
            detail = f'ffmpeg made {sum(1 for _ in temp.glob("*.jpg"))} of {expected} frames' + (
                ' or no audio.wav' if audio else '')
        shutil.rmtree(temp, ignore_errors=True)
        return 'failed', 0, 0, time.time() - started, detail
    if out.exists():
        shutil.rmtree(out)
    temp.rename(out)
    frames = sum(1 for _ in out.glob('*.jpg'))
    size = sum(f.stat().st_size for f in out.iterdir() if f.is_file())
    return 'converted', frames, size, time.time() - started, None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('names', nargs='*', help='movies to convert (default: all); folder or disc name, any case')
    ap.add_argument('--force', action='store_true', help='convert again even if the folder is complete')
    ap.add_argument('--ffmpeg', help='path to ffmpeg (else BF_FFMPEG, PATH, imageio-ffmpeg)')
    ap.add_argument('--jobs', type=int, default=min(4, os.cpu_count() or 1), help='movies at once (default: up to 4)')
    args = ap.parse_args()
    if not MOVIES.is_dir():
        raise SystemExit(f'{MOVIES} not found: copy the disc into Brute Force/ first')
    ffmpeg = find_ffmpeg(args.ffmpeg)
    OUT.mkdir(parents=True, exist_ok=True)
    names = campaign_names()
    movies = []
    by_name = {}
    for source in sorted(MOVIES.glob('*.bik'), key=lambda p: p.stem.lower()):
        name = names.get(source.stem.lower(), source.stem)
        movies.append((source, name))
        by_name[name.lower()] = (source, name)
        by_name[source.stem.lower()] = (source, name)
    if args.names:
        todo = []
        seen = set()
        for wanted in args.names:
            hit = by_name.get(wanted.lower())
            if not hit:
                raise SystemExit(f'no movie named {wanted!r} in {MOVIES}')
            if hit[1].lower() not in seen:
                seen.add(hit[1].lower())
                todo.append(hit)
    else:
        todo = movies
    print(f'{"converting" if args.force else "checking"} {len(todo)} movie(s) with {ffmpeg}', flush=True)
    run = []
    for source, name in todo:
        fps, _, audio = recipe(source)
        expected = expected_frames(source, fps)
        if not args.force and complete(OUT / name, expected, audio):
            print(f'skip   {name} (already converted)')
        else:
            run.append((source, name))
    if not run:
        print(f'nothing to convert ({len(todo)} movie(s) already complete)')
        return 0
    converted = failed = 0
    total_frames = total_bytes = 0
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        futures = {pool.submit(convert_one, ffmpeg, source, name, args.force): name for source, name in run}
        for fut in concurrent.futures.as_completed(futures):
            name = futures[fut]
            status, frames, size, seconds, error = fut.result()
            if status == 'converted':
                converted += 1
                total_frames += frames
                total_bytes += size
                print(f'done   {name}: {frames} frames, {size / 1e6:.1f} MB, {seconds:.1f} s', flush=True)
            else:
                failed += 1
                print(f'FAILED {name}: {error}', flush=True)
    print(f'{converted} converted ({total_frames} frames, {total_bytes / 1e6:.1f} MB), {failed} failed')
    return 1 if failed else 0


if __name__ == '__main__':
    sys.exit(main())
