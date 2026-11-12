You are render worker SLICE_K of 8 for DFO Online's sprite-forge bulk re-render. Your only job is to run one slice of a prepared render plan and push the strips it draws. Do not change any code, test, doc or plan file. Do not open a pull request.

Repository: lattymoy/dfo-online-source. Base branch: forge-render-base. Your branch: forge-render-slice-SLICE_K.

## Setup
1. `git fetch origin forge-render-base && git checkout -B forge-render-slice-SLICE_K origin/forge-render-base`
2. `pip install bpy==5.2.3 scipy cma`. Python 3.13 is needed; bpy 5.2.3 ships a cp313 wheel.
3. Check: `python3 -c "import bpy; print(bpy.app.version_string)"` prints 5.2.3.
4. Read how many runs your slice has: `python3 -c "import json; print(len(json.load(open('tools/sprite-forge/render-plan.json'))['slices'][SLICE_K]['runs']))"`. Call it N.

## The loop, for i = 0 .. N-1, in order
Each run takes up to about an hour. Run it as a background command (Bash with run_in_background, timeout 7200000), then end your turn and wait for its completion notice. Do not poll or sleep.

    python3 -I tools/sprite-forge/bulk.py run --plan tools/sprite-forge/render-plan.json --slice SLICE_K --only i --samples 64 > /tmp/run-i.log 2>&1

When run i finishes:
- If it exited non-zero, read the end of /tmp/run-i.log and retry it once. If it fails again, stop and report the error. Leave the runs after it undone.
- If it succeeded:
  1. `git status --short` must show changes only under public/art/studio/forge/layers/, plus src/systems/studioArt/forgeLooks.json and tools/sprite-forge/fitted/. If anything else changed, stop and report it.
  2. `git add -A public/art/studio/forge/layers src/systems/studioArt/forgeLooks.json tools/sprite-forge/fitted`
  3. `git commit -m "Forge bulk render: slice SLICE_K, run i"`
  4. `git push -u origin forge-render-slice-SLICE_K`. On a network error, retry up to 4 times with backoff of 2, 4, 8 and 16 s.
  5. Then start run i+1.

If your session restarts mid-slice, find the last committed run from `git log --oneline`, and continue from the next one.

## When all N runs are pushed
Reply with one line: "slice SLICE_K done: N runs pushed, last commit <sha>". Then stop.
