// The harness's own check: a plain box, so a failed vite or chromium start shows up before any window does.
export async function mount() {
  const d = document.createElement('div');
  d.style.cssText = 'position:fixed;left:100px;top:100px;width:200px;height:100px;background:#c84';
  document.body.appendChild(d);
}
