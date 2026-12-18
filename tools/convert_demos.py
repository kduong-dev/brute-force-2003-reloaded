#!/usr/bin/env python3
"""
convert_demos.py - convert the Xbox "Game Demos" launcher (demos.xbe, the CDX disc
launcher) into the assets Reloaded's front end plays: its UI pictures, sounds,
preview pictures and the demo disc's videos.

  python tools/convert_demos.py              # everything (UI and all videos)
  python tools/convert_demos.py halo2        # just these videos (UI assets too)
  python tools/convert_demos.py --force      # convert again

Reads the disc's files (Brute Force/cdxmedia/{cdx.inx,cdx.xpr,cdx.xwb,
ArialUni.Ttf,ambient/ambient.wma}, the PNG previews the config names and
Brute Force/videos/*.{bik,xmv}) and writes decompiled/demos/:
  cdx.inx                        the launcher's config, copied as it is (UTF-16)
  ui/background.png              cdx.xpr texture 0 (1024 x 512, CDX's own screen)
  ui/xbox_logo.png               texture 1 (1024 x 512)
  ui/arrow_up.png, arrow_down.png        textures 2, 3 (32 x 16)
  ui/select_bar.png              texture 4 (256 x 64, the selected item's bar)
  ui/bar.png                     texture 5 (256 x 64)
  ui/loading_0.png, loading_1.png        textures 6, 7 (256 x 256)
  ui/arialuni.ttf                the launcher's font (ArialUni.Ttf)
  ui/sound_0.wav ... sound_5.wav cdx.xwb's six sounds, decoded to PCM
  ui/ambient.wav                 cdxmedia/ambient/ambient.wma (5:20, the menu bed)
  media/<lower path>             the PNG previews (media/fx/fx.png, media/mech/mechassault.png)
  videos/<stem>/0001.jpg ...     the videos the config names (amped2, fable,
                                  halo2, pso, sudeki), 30 fps JPEG, plus audio.wav

Videos are made in a hidden .<stem>.part folder and renamed when complete; a
complete folder has a .done marker (the frame count and the trim it was cut by)
and is skipped unless --force or the trim changed. A folder is named by the
video file's lower-case stem (halo2, amped2, fable, pso, sudeki). Amped2.xmv
starts black and silent for 5.4 s: VIDEO_TRIM cuts that lead-in.

Needs ffmpeg (as convert_movies.py finds it) and numpy + PIL for cdx.xpr.
Run from anywhere.
"""
import argparse
import os
import re
import shutil
import struct
import subprocess
import sys
import time
from pathlib import Path

import numpy as np
from PIL import Image

import tex_tool
import xwb_tool
from convert_movies import find_ffmpeg

ROOT = Path(__file__).resolve().parent.parent
GAME = ROOT / 'Brute Force'
OUT = ROOT / 'decompiled' / 'demos'
CDX = GAME / 'cdxmedia'
VIDEO_FPS = 30

# The textures of cdx.xpr (XPR0), in the file's order, and the names they are written as.
XPR_TEXTURES = ['background', 'xbox_logo', 'arrow_up', 'arrow_down', 'select_bar', 'bar', 'loading_0', 'loading_1']

# A video's leading black and silent stretch to cut, as (seconds, its audio sample rate):
# Amped2.xmv holds 163 black 30 fps frames (two black keyframes, at 0 and 5.005 s)
# and 6 s of silent audio before its first picture at 5.438 s (the Xbox glow): the
# cut is 163 / 30 = 5.433 s. The picture is cut by time, the sound by sample count
# (the XMV demuxer's audio timestamps don't follow the samples), so both start at
# the first picture and stay in sync.
VIDEO_TRIM = {'amped2': (5.433, 48000)}


def parse_cdx_inx(path):
    """The values and bare words of cdx.inx, as {section: [(key, value), ...]} (the tool only
    needs the Preview, FileName and DefaultPreviewImage values)."""
    text = path.read_bytes().decode('utf-16')
    sections = {}
    section = None
    for raw in text.splitlines():
        line = raw.strip()
        if not line or line.startswith('#'):
            continue
        if line.startswith('[') and line.endswith(']'):
            section = line[1:-1]
            sections.setdefault(section, [])
            continue
        if section is None:
            continue
        # a value is quoted; a '#' outside quotes starts a comment
        key = None
        value = None
        if '=' in line:
            key, value = line.split('=', 1)
            key = key.strip()
        else:
            value = line
        # cut a comment that is not inside quotes
        in_quote = False
        kept = []
        for ch in value:
            if ch == '"':
                in_quote = not in_quote
            if ch == '#' and not in_quote:
                break
            kept.append(ch)
        value = ''.join(kept).strip()
        if value.startswith('"') and value.endswith('"') and len(value) >= 2:
            value = value[1:-1]
        sections[section].append((key, value))
    return sections


def write_png(path, image):
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path)


def extract_xpr(src, out_dir, force):
    """Decode cdx.xpr (XPR0: 20-byte resource entries, DXT3 blocks or Morton-swizzled
    A8R8G8B8) to the PNGs XPR_TEXTURES names."""
    b = src.read_bytes()
    header = struct.unpack_from('<4sII', b, 0)
    if header[0] != b'XPR0':
        raise SystemExit(f'{src} is not an XPR0 file')
    hdr_size = header[2]
    off = 0x0c
    i = 0
    while off + 20 <= hdr_size:
        common, data, _, gpu, size = struct.unpack_from('<5I', b, off)
        if common == 0xffffffff:
            break
        if i >= len(XPR_TEXTURES):
            break
        name = XPR_TEXTURES[i] + '.png'
        dest = out_dir / name
        if force or not dest.is_file():
            fmt = (gpu >> 8) & 0xff
            width_bits = (gpu >> 20) & 0xf
            height_bits = (gpu >> 24) & 0xf
            w = (1 << width_bits) if width_bits else ((size & 0xfff) + 1)
            h = (1 << height_bits) if height_bits else (((size >> 12) & 0xfff) + 1)
            start = hdr_size + data
            if fmt == 0x0e:  # DXT3, 16 bytes a 4x4 block
                n = ((w + 3) // 4) * ((h + 3) // 4) * 16
                img = tex_tool.dxt_image(fmt, w, h, b[start:start + n]).convert('RGBA')
            elif fmt == 0x06:  # A8R8G8B8, Morton-swizzled, stored B G R A
                a = np.frombuffer(b[start:start + w * h * 4], np.uint8).reshape(-1, 4)
                a = a[tex_tool.swizzle_map(w, h)]
                img = Image.fromarray(a[:, [2, 1, 0, 3]].reshape(h, w, 4), 'RGBA')
            else:
                raise SystemExit(f'{src}: texture {i} has unhandled format 0x{fmt:02x}')
            write_png(dest, img)
            print(f'{dest.relative_to(ROOT)}  ({w} x {h})')
        off += 20
        i += 1


def extract_sounds(src, out_dir, force):
    """Decode cdx.xwb's six waves to ui/sound_N.wav."""
    if not src.is_file():
        print(f'no wave bank at {src}')
        return
    bank = xwb_tool.WaveBank.load(str(src))
    for i, entry in enumerate(bank.entries):
        dest = out_dir / f'sound_{i}.wav'
        if force or not dest.is_file():
            pcm = xwb_tool.entry_to_pcm(entry)
            xwb_tool.write_pcm_wav(str(dest), pcm, entry.rate)
            print(f'{dest.relative_to(ROOT)}  ({xwb_tool.fmt_desc(entry)}, {entry.duration:.2f}s)')


def convert_ambient(ffmpeg, src, dest, force):
    """Decode the CDX ambient bed (ambient.wma) to stereo 44.1 kHz WAV."""
    if force or not dest.is_file():
        dest.parent.mkdir(parents=True, exist_ok=True)
        cmd = [ffmpeg, '-hide_banner', '-loglevel', 'error', '-nostdin', '-y', '-i', str(src),
               '-ac', '2', '-ar', '44100', str(dest)]
        run = subprocess.run(cmd, capture_output=True, text=True)
        if run.returncode != 0:
            print(f'ambient: ffmpeg failed: {run.stderr.strip()}')
            return
        print(f'{dest.relative_to(ROOT)}  ({dest.stat().st_size // 1024} KB)')


def convert_video(ffmpeg, source, name, force):
    """Convert one video (Bink .bik or WMV2 .xmv) to videos/<name>/{0001.jpg...,audio.wav}."""
    out = OUT / 'videos' / name
    trim, rate = VIDEO_TRIM.get(name, (0.0, 0))
    # (.done's lines after the frame count name the trim, so a folder converted before
    # a VIDEO_TRIM entry, or with another cut, converts again; the other videos' old
    # frame-count-only markers still match)
    mark = f'trim {trim:g} {rate}' if trim else ''
    if not force and (out / '.done').is_file() and (out / 'audio.wav').is_file():
        done = (out / '.done').read_text().splitlines()
        if done[1:] == ([mark] if mark else []):
            print(f'{name}: already converted')
            return
    temp = OUT / 'videos' / f'.{name}.part'
    if temp.exists():
        shutil.rmtree(temp)
    temp.mkdir(parents=True)
    started = time.time()
    vf = f'fps={VIDEO_FPS}'
    af = []
    if trim:
        vf = f'trim=start={trim},setpts=PTS-STARTPTS,{vf}'
        af = ['-af', f'atrim=start_sample={round(trim * rate)},asetpts=PTS-STARTPTS']
    cmd = [ffmpeg, '-hide_banner', '-loglevel', 'error', '-nostdin', '-y', '-i', str(source),
           '-map', '0:v:0', '-vf', vf, '-q:v', '5', str(temp / '%04d.jpg'),
           '-map', '0:a:0?', *af, '-ac', '2', '-ar', '44100', str(temp / 'audio.wav')]
    run = subprocess.run(cmd, capture_output=True, text=True)
    if run.returncode != 0:
        shutil.rmtree(temp, ignore_errors=True)
        print(f'{name}: failed: {run.stderr.strip()}')
        return
    frames = len(list(temp.glob('*.jpg')))
    if frames == 0:
        shutil.rmtree(temp, ignore_errors=True)
        print(f'{name}: ffmpeg made no frames')
        return
    (temp / '.done').write_text(f'{frames}\n' + (f'{mark}\n' if mark else ''))
    if out.exists():
        shutil.rmtree(out)
    temp.rename(out)
    size = sum(f.stat().st_size for f in out.iterdir() if f.is_file())
    print(f'{name}: {frames} frames, {size // (1024 * 1024)} MB, {time.time() - started:.1f} s')


def main():
    ap = argparse.ArgumentParser(description='Convert the Xbox Game Demos launcher assets and videos.')
    ap.add_argument('videos', nargs='*', help='video names to convert (none: all the config names)')
    ap.add_argument('--force', action='store_true', help='convert again')
    ap.add_argument('--ffmpeg', help='ffmpeg to run')
    args = ap.parse_args()

    if not CDX.is_dir():
        raise SystemExit(f'{CDX} not found: put the disc files at Brute Force/')
    OUT.mkdir(parents=True, exist_ok=True)
    ui = OUT / 'ui'
    ui.mkdir(parents=True, exist_ok=True)
    media = OUT / 'media'

    sections = parse_cdx_inx(CDX / 'cdx.inx')
    inx_out = OUT / 'cdx.inx'
    if args.force or not inx_out.is_file():
        shutil.copyfile(CDX / 'cdx.inx', inx_out)
        print(f'{inx_out.relative_to(ROOT)}')

    extract_xpr(CDX / 'cdx.xpr', ui, args.force)

    # the launcher's own font
    font = CDX / 'ArialUni.Ttf'
    font_out = ui / 'arialuni.ttf'
    if font.is_file() and (args.force or not font_out.is_file()):
        shutil.copyfile(font, font_out)
        print(f'{font_out.relative_to(ROOT)}  ({font_out.stat().st_size // (1024 * 1024)} MB)')

    # PNG previews named by the config (DemosMenu's Mech/mechassault.png, Demo1's FX/FX.png)
    previews = set()
    videos = {}
    for pairs in sections.values():
        for key, value in pairs:
            if key == 'Preview' or key == 'DefaultPreviewImage':
                if value.lower().endswith('.png'):
                    previews.add(value)
                elif value.lower().endswith(('.bik', '.xmv')):
                    rel = value.replace('\\', '/')
                    videos.setdefault(Path(rel).stem.lower(), rel)
            elif key == 'FileName' and value.lower().endswith(('.bik', '.xmv')):
                rel = value.replace('\\', '/')
                videos.setdefault(Path(rel).stem.lower(), rel)
    for rel in sorted(previews):
        src = GAME / rel.replace('\\', '/')
        # the runtime looks previews up by their lower-case key (play_demos.rs key_of)
        dest = media / rel.replace('\\', '/').lower()
        if not src.is_file():
            print(f'preview: {src} not found')
            continue
        if args.force or not dest.is_file():
            dest.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(src, dest)
            print(f'{dest.relative_to(ROOT)}')

    extract_sounds(CDX / 'cdx.xwb', ui, args.force)

    ffmpeg = find_ffmpeg(args.ffmpeg)
    ambient = CDX / 'ambient' / 'ambient.wma'
    if ambient.is_file():
        convert_ambient(ffmpeg, ambient, ui / 'ambient.wav', args.force)

    wanted = [v.lower() for v in args.videos]
    names = sorted(videos) if not wanted else [n for n in sorted(videos) if n in wanted]
    for name in names:
        src = GAME / videos[name]
        if not src.is_file():
            print(f'{name}: {src} not found')
            continue
        convert_video(ffmpeg, src, name, args.force)


if __name__ == '__main__':
    main()
