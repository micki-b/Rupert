// Folders kept encrypted (#183), for their locks in the folder tree and the
// right-click menu. A folder inside one is kept encrypted too.
import { api, type KeptFolder } from "./api.ts";

let folders = $state<KeptFolder[]>([]);

const within = (rel: string, dir: string) => dir === "" || rel === dir || rel.startsWith(dir + "/");

export const kept = {
  /** The folder that keeps `relPath` encrypted (itself or one above), if any. */
  by(sourceId: string, relPath: string): string | null {
    let found: string | null = null;
    for (const f of folders) {
      if (f.sourceId === sourceId && within(relPath, f.relPath) && (found === null || f.relPath.length < found.length)) {
        found = f.relPath;
      }
    }
    return found;
  },
  /** Kept encrypted by its own flag (Stop Keeping Encrypted… is for it). */
  is(sourceId: string, relPath: string): boolean {
    return folders.some((f) => f.sourceId === sourceId && f.relPath === relPath);
  },
  /** Read again from the index (after it changed). */
  async load(): Promise<void> {
    try {
      folders = await api.encryptedFolders();
    } catch {
      // Keeps what it had.
    }
  },
};
