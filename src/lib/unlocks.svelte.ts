// Protected PDFs (#183): counts up whenever Rupert learns a password or
// forgets them all, so pictures and details that depend on it are asked for
// again.
import { onPasswordsChanged } from "./api.ts";

let count = $state(0);
let started = false;

export const unlocks = {
  get n(): number {
    return count;
  },
};

/** Once, in the window that shows documents. */
export function watchUnlocks(): void {
  if (started) return;
  started = true;
  onPasswordsChanged(() => (count += 1));
}
