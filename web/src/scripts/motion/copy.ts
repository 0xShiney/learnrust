/**
 * Copy buttons. One handler for the whole page: any button carrying
 * `data-copy` (the text to copy) or `data-copy-target` (a selector) gets the
 * same behaviour — copy, morph the icon to a check for 1.5s, announce it.
 *
 * Without JavaScript the buttons are simply absent from the interface, and the
 * text is still selectable, so nothing is lost.
 */

const RESET_MS = 1500;

export async function copyText(text: string): Promise<boolean> {
  try {
    await navigator.clipboard.writeText(text);
    return true;
  } catch {
    return false;
  }
}

function textFor(button: HTMLElement): string {
  const target = button.dataset.copyTarget;
  if (target) {
    const node = document.querySelector(target);
    return (node?.textContent ?? '').trim();
  }
  return button.dataset.copy ?? '';
}

function showState(button: HTMLElement, ok: boolean, label: string) {
  button.dataset.copied = ok ? 'true' : 'false';
  const live = button.querySelector<HTMLElement>('[data-copy-live]');
  if (live) live.textContent = ok ? label : 'Gagal menyalin';
  window.setTimeout(() => {
    delete button.dataset.copied;
    if (live) live.textContent = '';
  }, RESET_MS);
}

export function mount() {
  document.querySelectorAll<HTMLElement>('[data-copy], [data-copy-target]').forEach((button) => {
    if (button.dataset.copyBound === '1') return;
    button.dataset.copyBound = '1';
    button.addEventListener('click', async () => {
      const text = textFor(button);
      if (!text) return;
      const ok = await copyText(text);
      showState(button, ok, button.dataset.copyLabel ?? 'Tersalin');
    });
  });
}
