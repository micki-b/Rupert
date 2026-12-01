// Share… and Email… (#69, #102): straight away, or through SendDialog when
// a protected PDF is among the documents (#183) or a password is asked for.
import { api, type SendInfo, type ShareAt } from "#lib/api.ts";

export type ToSend = { sourceId: string; relPath: string; name?: string | null };

let asking = $state<{ docs: ToSend[]; how: "share" | "email" | "either"; at: ShareAt; info: SendInfo; only: boolean } | null>(null);

/** What SendDialog asks about. */
export const sendAsk = {
  get value() {
    return asking;
  },
  close() {
    asking = null;
  },
};

/** Sends documents, or asks first how protected ones should go. */
export async function sendDocs(docs: ToSend[], how: "share" | "email", at: ShareAt): Promise<void> {
  if (!docs.length) return;
  const info = await api.sendInfo(docs);
  if (info.protected) {
    asking = { docs, how, at, info, only: false };
    return;
  }
  await (how === "share" ? api.shareDocuments(docs, at, null) : api.emailDocuments(docs, null));
}

/** Share with a Password…: PDFs go protected with a password of their own. */
export async function sendWithPassword(docs: ToSend[], at: ShareAt): Promise<void> {
  if (!docs.length) return;
  asking = { docs, how: "either", at, info: await api.sendInfo(docs), only: true };
}
