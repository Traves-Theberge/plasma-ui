"""Per-run medians and nearest-rank p95s. Clock is monotonic, in nanoseconds."""
from math import ceil
from pathlib import Path
from statistics import median
from argparse import ArgumentParser


def pair(values, scale=1e6):
    samples = sorted(x/scale for x in values)
    if not samples:
        raise ValueError('no samples')
    return f'{median(samples):.3f}/{samples[ceil(.95*len(samples))-1]:.3f}'


def report(path, check_filter):
    lines = [s.split() for s in path.read_text().splitlines() if s.strip()]
    pixels = [int(r[1]) for r in lines if r[0] == 'pixel']
    print(path, 'XTest to pixel ms', len(pixels), pair(pixels))
    if len(pixels) != 40:
        raise ValueError(f'expected 40 pixel transitions, got {len(pixels)}')
    if path.name == 'plain.log':
        return
    print(' '.join(next(r for r in lines if r[0] == 'adapter')))
    for name in ['filter', 'resize', 'scroll']:
        requests = [int(r[2]) for r in lines if r[:2] == ['request',name]]
        if len(requests) != 72:
            raise ValueError(f'expected 72 {name} requests, got {len(requests)}')
        start = requests[0]
        end = next(int(r[2]) for r in lines if r[:2] == ['end',name])
        def rows(label):
            return [[int(v) for v in r[1:]] for r in lines
                    if r[0] == label and start <= int(r[1]) < end]
        frames = rows('frame')
        if not frames or not all(f[5] == 1 for f in frames):
            raise ValueError(f'missing or failed {name} presentation')
        print(name, len(frames), 'presents', end=' ')
        if path.name == 'alloc.log':
            for label in ['update','draw','host']:
                a = rows(label)
                blocks = sum(r[1] for r in a)
                size = sum(r[2] for r in a)
                print(f'{label} calls/allocs/bytes',len(a),blocks,size,end=' ')
                if check_filter and name == 'filter':
                    if len(a) < 72 or (label == 'update' and len(a) != 72):
                        raise ValueError(f'incomplete filter sample for {label}: {len(a)}')
                    if blocks or size:
                        raise ValueError(f'filter {label} allocated {blocks} blocks / {size} bytes')
            print()
        elif path.name == 'gpu.log':
            if not any(f[6] for f in frames):
                print('GPU timestamps unavailable')
            else:
                print('GPU pass us', pair([f[6] for f in frames],1000))
        else:
            intervals = [b[4]-a[4] for a,b in zip(frames,frames[1:])]
            print('ms spacing',pair(intervals),'over 25ms',sum(i>25e6 for i in intervals),
                  'renderer',pair([f[4]-f[0] for f in frames]),
                  'post-submit',pair([f[4]-f[3] for f in frames]),
                  'pre-submit',pair([f[2]-f[0] for f in frames]))
            if len(frames[0]) > 9:
                print('surface present ms',pair([f[9] for f in frames]),'sum',round(sum(f[9] for f in frames)/1e6,2))
            cfg = rows('configure')
            if cfg:
                print(len(cfg), 'configure ms',pair([b-a for a,b in cfg]))


parser = ArgumentParser(description=__doc__)
parser.add_argument('traces', type=Path, nargs='+')
parser.add_argument('--check-filter', action='store_true',
                    help='Require all 72 edits and zero Blood allocations in every filter scope')
args = parser.parse_args()
if args.check_filter and not any(path.name == 'alloc.log' for path in args.traces):
    parser.error('--check-filter needs an alloc.log trace')
for path in args.traces:
    report(path, args.check_filter)
