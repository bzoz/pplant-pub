#!/usr/bin/env bash
# Nagrywa spacer i sklada dwa pliki: target/film/spacer.mp4 (1080p60) i spacer-lekki.mp4 (720p30, ponizej 30 MB). PY: python z playwright.
set -euo pipefail
cd "$(dirname "$0")/../.."; "${PY:-python}" tools/film/kreci.py film; cd target/film
IN=(-v error -y -r 60 -f h264 -i obraz.h264 -f f32le -ar 48000 -ac 2 -i dzwiek.f32); A=(-af "loudnorm=I=-20:TP=-2:LRA=11" -ar 48000 -c:a aac)
ffmpeg "${IN[@]}" -c:v libx264 -preset fast -crf 21 -pix_fmt yuv420p "${A[@]}" -b:a 160k -movflags +faststart -shortest spacer.mp4 &
ffmpeg "${IN[@]}" -vf fps=30,scale=1280:-2:flags=lanczos -c:v libx264 -preset medium -b:v 1350k -maxrate 2600k -bufsize 5200k -pix_fmt yuv420p "${A[@]}" -b:a 96k -movflags +faststart -shortest spacer-lekki.mp4 &
wait; rm -f obraz.h264 dzwiek.f32; ls -l *.mp4
