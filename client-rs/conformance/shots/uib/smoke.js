// A check that the harness mounts: one dark square.
export async function mount() {
  const d = document.createElement('div');
  d.style.cssText = 'position:fixed;left:100px;top:100px;width:200px;height:200px;background:#334';
  document.body.appendChild(d);
}
