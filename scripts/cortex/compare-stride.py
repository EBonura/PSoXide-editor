"""Compare two NTSC Stride captures at gameplay speed and half speed."""

import argparse
import csv
from pathlib import Path
import subprocess

from PIL import Image, ImageDraw, ImageFont


def ticks(folder, start, count):
    with (folder / "run.csv").open() as log:
        rows = [
            int(r["route_tick"])
            for r in csv.DictReader(log)
            if int(r["port1_polls"]) >= start
        ][:count]
    if len(rows) != count or rows != list(range(rows[0], rows[0] + count)):
        raise ValueError(
            f"{folder} needs {count} consecutive refreshes from poll {start}"
        )
    return rows


def frame(folder, tick):
    path = folder / f"tick-{tick:06}.ppm"
    with Image.open(path if path.exists() else path.with_suffix(".png")) as im:
        if im.size != (320, 240):
            raise ValueError(f"Expected a 320x240 framebuffer at {path}")
        return im.convert("RGB")


def render(paths, times, stream):
    # Hold real frames twice for slow motion. Never interpolate a game pose.
    font = ImageFont.load_default(size=22)
    for close in [False, True]:
        canvas = Image.new("RGB", (1296, 544), "#071018")
        draw = ImageDraw.Draw(canvas)
        label = "HALF SPEED    /    DETAIL" if close else "REAL TIME"
        for x, title, color in [
            (16, "EARLIER", "#b0c3d4"),
            (672, "CURRENT", "#79efdc"),
        ]:
            draw.text((x, 18), title, fill=color, font=font)
        draw.text((1276, 18), label, fill="#b0c3d4", font=font, anchor="ra")
        for pair in zip(*times):
            for x, folder, tick in zip((0, 656), paths, pair):
                im = frame(folder, tick)
                if close:
                    im = im.crop((48, 72, 272, 240))
                canvas.paste(im.resize((640, 480), Image.Resampling.NEAREST), (x, 64))
            pixels = canvas.tobytes()
            stream.write(pixels)
            if close:
                stream.write(pixels)


def sheet(paths, polls, output):
    """Sample the first displayed image at or after each pad poll."""
    canvas = Image.new("RGB", (144 + 328 * len(polls), 608), "#071018")
    draw = ImageDraw.Draw(canvas)
    font = ImageFont.load_default(size=21)
    for j, (folder, title, color) in enumerate(
        zip(paths, ("EARLIER", "CURRENT"), ("#b0c3d4", "#79efdc"))
    ):
        top = 54 + j * 276
        draw.text((16, top + 120), title, fill=color, font=font)
        with (folder / "run.csv").open() as log:
            rows = list(csv.DictReader(log))
        for i, poll in enumerate(polls):
            row = next((r for r in rows if int(r["port1_polls"]) >= poll), None)
            if row is None:
                raise ValueError(f"{folder} did not reach poll {poll}")
            x = 136 + i * 328
            if j == 0:
                draw.text((x, 15), f"PAD POLL   {poll}", fill="#dfeaf1", font=font)
            im = frame(folder, int(row["route_tick"])).crop((80, 98, 240, 232))
            canvas.paste(im.resize((320, 268), Image.Resampling.NEAREST), (x, top))
    with output.open("xb") as f:
        canvas.save(f, format="PNG")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", nargs=2, type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--start", type=int, default=450)
    parser.add_argument("--refreshes", type=int, default=144)
    parser.add_argument(
        "--polls",
        type=int,
        nargs="+",
        help="write paired crops at these pad polls to a PNG instead of a video",
    )
    args = parser.parse_args()
    if args.refreshes <= 0 or args.start < 0:
        parser.error("Choose a nonnegative start and positive refresh count")
    first, second = [(folder / "tape.csv").read_bytes() for folder in args.captures]
    if first != second or not first.startswith(b"psoxide-tape,v2,clock=pad_poll"):
        parser.error("Use matching pad-poll tapes")
    if args.polls:
        if args.output.suffix.lower() != ".png" or min(args.polls) < 0:
            parser.error("Use a PNG path and nonnegative poll numbers for a sheet")
        sheet(args.captures, args.polls, args.output)
        return
    times = [ticks(folder, args.start, args.refreshes) for folder in args.captures]
    command = [
        "ffmpeg",
        "-n",
        "-loglevel",
        "error",
        "-f",
        "rawvideo",
        "-pix_fmt",
        "rgb24",
        "-s",
        "1296x544",
        "-r",
        "60",
        "-i",
        "-",
        "-c:v",
        "libx264",
        "-crf",
        "14",
        "-pix_fmt",
        "yuv420p",
        "-movflags",
        "+faststart",
        args.output,
    ]
    with subprocess.Popen(command, stdin=subprocess.PIPE) as encoder:
        render(args.captures, times, encoder.stdin)
    if encoder.returncode:
        raise subprocess.CalledProcessError(encoder.returncode, command)


if __name__ == "__main__":
    main()
