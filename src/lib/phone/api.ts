// Typed wrappers around the phone app's commands (mobile/src/lib.rs).

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { locale, type LanguageInfo } from "#lib/i18n/index.ts";
import type {
  AssistantAction,
  AssistantStep,
  Entry,
  FavoriteFolder,
  Hit,
  IndexStats,
  Progress,
  Provider,
  ReminderItem,
  SavedSearch,
  TagCount,
  TagMode,
} from "#lib/api.ts";

export type { AssistantAction, AssistantStep, FavoriteFolder, ReminderItem, SavedSearch };

/** Coming up on the phone (#162): every document due and not done, or with
 * `done` those marked done; the counts are for the Library's row. */
/** Search by meaning on the phone (#176). */
export interface PhoneMeaning {
  /** Not on 32-bit Android phones. */
  available: boolean;
  enabled: boolean;
  /** The search results' offer was answered. */
  offered: boolean;
  /** The model is on the phone. */
  installed: boolean;
  downloading: boolean;
  /** Bytes downloaded, of `size`. */
  done: number;
  size: number;
  error: string | null;
  waitingForWifi: boolean;
  /** On cellular: ask before downloading. */
  askCellular: boolean;
  /** Documents a computer prepared, of all with text. */
  ready: number;
  total: number;
}

export interface PhoneComingUp {
  items: ReminderItem[];
  open: number;
  overdue: number;
  done: number;
}

export type { Entry, Hit, Progress, TagCount };

export interface PhoneSource {
  id: string;
  name: string;
  provider: Provider;
  available: boolean;
  /** Added only so the inbox shows in the library; not a library folder. */
  inbox: boolean;
}

export interface AppVersion {
  /** "0.1.1". */
  version: string;
  /** Apple's build number, when it differs from the version. */
  build: string | null;
  /** A debug build, not one from the App Store. */
  development: boolean;
}

export interface Overview {
  /** Saved folders have been reopened. */
  ready: boolean;
  sources: PhoneSource[];
  /** Name of the folder scans go to. */
  inbox: string | null;
  /** The cloud service it's on; null: a folder in Files. */
  inboxService: CloudService | null;
  /** Where to browse the inbox in the library. */
  inboxPlace: { sourceId: string; relPath: string } | null;
  stats: IndexStats;
  progress: Progress;
}

export interface Listed extends Entry {
  meta: { title: string | null; tags: string[]; favorite: boolean; documentDate: string | null; protected: boolean } | null;
}

export interface DocInfo extends Hit {
  notes: string | null;
  textState: "extracted" | "catalog" | "sidecar" | "empty" | "cloudOnly" | "unsupported" | "locked" | "failed";
}

export type ScanMode = "color" | "gray" | "bw";

/** What `sendShared` did: the names the documents got, and why others wait. */
export interface SharedSent {
  sent: string[];
  problems: string[];
  /** Files that aren't documents, removed without sending. */
  refused: string[];
}

export interface ScanSettings {
  mode: ScanMode;
  /** Output resolution (the page's long side taken as 11 inches). */
  dpi: number;
}

/** Ask Rupert on this iPhone (Apple Intelligence). */
export interface AssistantStatus {
  /** It can answer now. */
  available: boolean;
  /** The iPhone can run Apple Intelligence: offer Ask Rupert, with `message`. */
  capable: boolean;
  /** Why it can't answer now. */
  message: string | null;
}

export interface AssistantReply {
  text: string;
  steps: AssistantStep[];
  actions: AssistantAction[];
  /** Stopped; nothing was answered or shown. */
  stopped: boolean;
}

export interface OneDriveStatus {
  /** This build has the app's Microsoft registration. */
  configured: boolean;
  signedIn: boolean;
  account: string | null;
  /** The last indexing problem, if any. */
  error: string | null;
  progress: Progress;
}

export interface OneDriveFolder {
  id: string;
  name: string;
}

/** A cloud service the phone reaches through its web API. */
export type CloudService = "onedrive" | "googledrive";

/** Google Drive's status has the same shape as OneDrive's. */
export type CloudStatus = OneDriveStatus;

export const phone = {
  overview: () => invoke<Overview>("overview"),
  appVersion: () => invoke<AppVersion>("app_version"),
  /** Whether the scan link (#124) opened Rupert since this was last asked. */
  takeScanLink: () => invoke<boolean>("take_scan_link"),
  openPrivacyPolicy: () => invoke<void>("open_privacy_policy"),
  setLanguage: (language: string | null) => invoke<LanguageInfo>("set_language", { language }),
  refresh: () => invoke<void>("refresh"),
  addFolder: () => invoke<boolean>("add_folder"),
  removeFolder: (id: string) => invoke<void>("remove_folder", { id }),
  chooseInbox: () => invoke<boolean>("choose_inbox"),
  listDir: (sourceId: string, relPath: string) => invoke<Listed[]>("list_dir", { sourceId, relPath }),
  search: (text: string, tags: string[], tagMode: TagMode, favoritesOnly: boolean) =>
    invoke<Hit[]>("search", { query: { text, tags, tagMode, favoritesOnly } }),
  tags: () => invoke<TagCount[]>("list_tags"),
  favoriteFolders: () => invoke<FavoriteFolder[]>("favorite_folders"),
  /** Saved searches (#110) from the library's folders, read-only (#162). */
  savedSearches: () => invoke<SavedSearch[]>("saved_searches"),
  runSavedSearch: (s: SavedSearch) => {
    const { sourceId, ...search } = s;
    return invoke<Hit[]>("run_saved_search", { sourceId, search });
  },
  comingUp: (done: boolean) => invoke<PhoneComingUp>("coming_up", { done }),
  /** Search by meaning (#176): the setting, the model and how many documents are ready. */
  meaningStatus: () => invoke<PhoneMeaning>("meaning_status"),
  /** On cellular without `allowCellular`, nothing downloads and `askCellular` is set. */
  setMeaning: (on: boolean, allowCellular = false) => invoke<PhoneMeaning>("set_meaning", { on, allowCellular }),
  meaningWaitWifi: () => invoke<PhoneMeaning>("meaning_wait_wifi"),
  /** Downloads the model now if it's waiting for Wi-Fi and the phone is on Wi-Fi. */
  meaningResume: () => invoke<void>("meaning_resume"),
  dismissMeaningOffer: () => invoke<void>("dismiss_meaning_offer"),
  /** Close in meaning to a search, without the documents already shown. */
  searchRelated: (
    text: string,
    tags: string[],
    tagMode: TagMode,
    favoritesOnly: boolean,
    shown: { sourceId: string; relPath: string }[],
  ) => invoke<Hit[]>("search_related", { query: { text, tags, tagMode, favoritesOnly }, shown }),
  setFolderFavorite: (sourceId: string, relPath: string, favorite: boolean) =>
    invoke<void>("set_folder_favorite", { sourceId, relPath, favorite }),
  document: (sourceId: string, relPath: string) => invoke<DocInfo | null>("document", { sourceId, relPath }),
  /** `false`: a protected PDF (#183) that needs its password first. */
  open: (sourceId: string, relPath: string, password: string | null = null) =>
    invoke<boolean>("open_document", { sourceId, relPath, password }),
  /** Passwords of protected PDFs kept on the phone (keychain, Android Keystore). */
  pdfPasswords: () => invoke<number>("pdf_passwords_count"),
  forgetPdfPasswords: () => invoke<void>("forget_pdf_passwords"),
  /** The phone's share sheet for a document (#69); a PDF goes without its notes unless they're included. */
  share: (sourceId: string, relPath: string, at: [number, number, number, number]) =>
    invoke<void>("share_document", { sourceId, relPath, at }),
  sendNotes: () => invoke<boolean>("send_notes"),
  setSendNotes: (on: boolean) => invoke<void>("set_send_notes", { on }),
  /** The saved file name, or null if the scan was cancelled. */
  scan: (name: string, settings: ScanSettings) => invoke<string | null>("scan", { name, settings }),
  /** Sends documents shared from other apps that wait on the phone to the inbox. */
  sendShared: () => invoke<SharedSent>("send_shared"),
  onedriveStatus: () => invoke<OneDriveStatus>("onedrive_status"),
  /** `false` if cancelled. */
  onedriveSignIn: () => invoke<boolean>("onedrive_sign_in"),
  onedriveSignOut: () => invoke<void>("onedrive_sign_out"),
  /** Subfolders; `null` for the top level. */
  onedriveFolders: (id: string | null) => invoke<OneDriveFolder[]>("onedrive_folders", { id }),
  addOnedriveFolder: (itemId: string, name: string) => invoke<void>("add_onedrive_folder", { itemId, name }),
  /** `path`: the folders from the top of OneDrive down to the inbox. */
  setOnedriveInbox: (itemId: string, name: string, path: OneDriveFolder[]) =>
    invoke<void>("set_onedrive_inbox", { itemId, name, path }),
  assistantStatus: () => invoke<AssistantStatus>("assistant_status"),
  assistantSend: (text: string) => invoke<AssistantReply>("assistant_send", { text }),
  assistantCancel: () => invoke<void>("assistant_cancel"),
  assistantReset: () => invoke<void>("assistant_reset"),
  gdriveStatus: () => invoke<CloudStatus>("gdrive_status"),
  /** `false` if cancelled. */
  gdriveSignIn: () => invoke<boolean>("gdrive_sign_in"),
  gdriveSignOut: () => invoke<void>("gdrive_sign_out"),
  /** Subfolders; `null` for the top of My Drive. */
  gdriveFolders: (id: string | null) => invoke<OneDriveFolder[]>("gdrive_folders", { id }),
  addGdriveFolder: (itemId: string, name: string) => invoke<void>("add_gdrive_folder", { itemId, name }),
  /** `path`: the folders from the top of My Drive down to the inbox. */
  setGdriveInbox: (itemId: string, name: string, path: OneDriveFolder[]) =>
    invoke<void>("set_gdrive_inbox", { itemId, name, path }),
};

export const onProgress = (f: (p: Progress) => void): Promise<UnlistenFn> =>
  listen<Progress>("index-progress", (e) => f(e.payload));
export const onIndexChanged = (f: () => void): Promise<UnlistenFn> => listen("index-changed", () => f());
export const onRemoteProgress = (f: (p: Progress) => void): Promise<UnlistenFn> =>
  listen<Progress>("remote-progress", (e) => f(e.payload));
export const onFoldersReady = (f: () => void): Promise<UnlistenFn> => listen("folders-ready", () => f());
/** Search by meaning's model is downloading, arrived, or failed (#176). */
export const onMeaningStatus = (f: (s: PhoneMeaning) => void): Promise<UnlistenFn> =>
  listen<PhoneMeaning>("meaning-status", (e) => f(e.payload));
/** The scan link opened Rupert while it was running (iPhone). */
export const onScanLink = (f: () => void): Promise<UnlistenFn> => listen("scan-link", () => f());

/** "Scan 2026-11-18 15.04.12", in local time (same as the desktop). */
export function scanName(d = new Date()): string {
  const p = (n: number) => String(n).padStart(2, "0");
  return `Scan ${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}.${p(d.getMinutes())}.${p(d.getSeconds())}`;
}

/** "2026-03-14" → "Mar 14, 2026". */
export function formatDocDate(iso: string | null): string {
  if (!iso) return "";
  const [y, m, d] = iso.split("-").map(Number);
  return new Date(y, m - 1, d).toLocaleDateString(locale(), { dateStyle: "medium" });
}
export const onAssistantStep = (f: (step: AssistantStep) => void): Promise<UnlistenFn> =>
  listen<AssistantStep>("assistant-step", (e) => f(e.payload));
