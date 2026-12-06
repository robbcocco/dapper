import { Menu, MenuItem as NativeItem, CheckMenuItem, Submenu, PredefinedMenuItem } from '@tauri-apps/api/menu';
import { LogicalPosition } from '@tauri-apps/api/dpi';

/** `checked` set → check item; `submenu` set → nested menu; `{ separator: true }` → divider. */
export type MenuItem =
  | { id: string; label: string; enabled?: boolean; checked?: boolean; submenu?: MenuItem[] }
  | { separator: true };
export const separator: MenuItem = { separator: true };

type Native = NativeItem | CheckMenuItem | Submenu | PredefinedMenuItem;

async function build(items: MenuItem[], pick: (id: string) => void, created: Native[]): Promise<Native[]> {
  return Promise.all(
    items.map(async (it): Promise<Native> => {
      let node: Native;
      if ('separator' in it) {
        node = await PredefinedMenuItem.new({ item: 'Separator' });
      } else {
        const enabled = it.enabled ?? true;
        if (it.submenu) {
          node = await Submenu.new({ text: it.label, enabled, items: await build(it.submenu, pick, created) });
        } else {
          const action = (): void => pick(it.id);
          if (it.checked !== undefined) {
            node = await CheckMenuItem.new({ id: it.id, text: it.label, enabled, checked: it.checked, action });
          } else {
            node = await NativeItem.new({ id: it.id, text: it.label, enabled, action });
          }
        }
      }
      created.push(node);
      return node;
    }),
  );
}

declare global {
  /** Dev-only seam for the e2e harness (app/e2e/prelude.js): native menus can't be driven from the DOM. */
  interface Window {
    __e2eMenu?: (items: MenuItem[]) => Promise<string | null>;
  }
}

/**
 * Pops a native context menu at `at` (client coords; defaults to the cursor) and
 * resolves with the chosen item id, or null when dismissed.
 */
export async function showContextMenu(items: MenuItem[], at?: { x: number; y: number }): Promise<string | null> {
  if (import.meta.env.DEV && window.__e2eMenu) return window.__e2eMenu(items);
  let chosen: string | null = null;
  const created: Native[] = [];
  const menu = await Menu.new({ items: await build(items, (id) => (chosen = id), created) });
  try {
    // popup() resolves once the menu closes; item actions arrive via IPC just before/after,
    // so yield a tick to let the action callback land.
    await menu.popup(at ? new LogicalPosition(at.x, at.y) : undefined);
    await new Promise((r) => setTimeout(r, 30));
    return chosen;
  } finally {
    await Promise.allSettled([menu.close(), ...created.map((item) => item.close())]);
  }
}
