# Windows observations, NSH 0.8.0 line

Observed on Windows Server 2022 (`DEVINBOX`) with the gallery run by:

```text
nsh -v run examples/gallery --target windows --fps
```

`line/0.8.0` itself did not compile its Windows development surface before the fixes on this branch, so the binary was built from `fix/line-080-windows-kit` at `7835c2a6a` (the line plus only those compile repairs). The fps fields below are mean/p50/p95/max milliseconds; `drawn` is the mean share of the window painted per frame in that second and `whole` counts whole-window frames.

## Partial redraw

Typing `Typing probe one two three four five six seven eight nine ten` into the AI Chat multiline field produced one busy second at `36/60` fps with `56` commits, `drawn 8%`, `whole 2`; frame cost was `2.11/1.38/4.83/24.54`, paint `0.92/0.75/3.32/3.53`, present `0.72/0.48/4.54/5.40`. The first focus/window transition frames before typing were whole-window frames; the typing frames themselves were partial.

Scrolling the Scroll demo's events box down six wheel steps and back up four produced `60/60` fps then `49/60` fps. The 60-fps second had `drawn 10%`, `whole 0`, frame `1.01/0.35/3.44/16.80`, paint `1.49/1.50/1.75/1.75`, present `2.69/2.62/3.54/3.54`; the 49-fps second had `drawn 8%`, `whole 0`, frame `0.63/0.01/3.11/6.53`, paint `1.42/1.44/1.68/1.68`, present `2.15/2.46/2.60/2.60`. Scrolling therefore redrew only a small part of the window and no whole frame.

## Dragging the window edge

Dragging the lower-right corner produced no black border in the captured frames. The content did not track every pointer position as a continuous frame stream: the monitor stayed at `0/60` fps around the drag except for isolated whole-window paints (`drawn 100%`, `whole 1`; paint about `4.7-5.3` ms mean, present about `6.9` ms mean). After the drag, narrow stale color slivers remained just outside the right edge in the post-drag screenshot; they were colored fragments of prior content, not black bands.

## Minimized and hidden

The gallery process was sampled once a second for 60 seconds with `Get-Counter`: 30 seconds minimized, then 30 seconds hidden. GPU used `\GPU Engine(pid_<pid>*)\Utilization Percentage`, summed across the process's engine instances; CPU used `\Process(nsh-windows-host)\% Processor Time`.

| state | samples | CPU average | CPU min/max | GPU average | GPU min/max |
|---|---:|---:|---:|---:|---:|
| minimized | 30 | 0.155% | 0.000% / 1.555% | 0.000% | 0.000% / 0.000% |
| hidden | 30 | 0.156% | 0.000% / 1.556% | 0.000% | 0.000% / 0.000% |

The per-second CSV is `C:\Users\Administrator\nsh080-hidden-counter.csv` on the measurement machine.

## IME candidate position

Not tested: the machine has only the US keyboard layout (`HKCU\Keyboard Layout\Preload` = `00000409`); no IME is installed.
