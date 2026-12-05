// Typed wrappers around the Rust commands in src-tauri/src/lib.rs.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { m } from "#lib/i18n/index.ts";

export type Provider = "local" | "icloud" | "onedrive" | "googledrive" | "dropbox";
export type FileKind = "pdf" | "image" | "office" | "text" | "email" | "other";
export type CloudState = "local" | "cloudOnly";

export interface Source {
  id: string;
  name: string;
  root: string;
  provider: Provider;
  showAllTypes: boolean;
  /** Download online-only documents to read their text, then free the space. */
  downloadOnlineOnly: boolean;
  /** Google Drive on Windows (#155): the person says its files are kept available offline. */
  offline: boolean;
  available: boolean;
  /** On a drive that doesn't say which files are on this computer (Google Drive on Windows). */
  streaming: boolean;
  /** The name told apart from another source's of the same name, "Documents (OneDrive)" (#206).
   * Only from the desktop's source list. */
  displayName?: string;
}

export interface Entry {
  name: string;
  relPath: string;
  isDir: boolean;
  kind: FileKind | null;
  size: number;
  modifiedMs: number | null;
  cloud: CloudState;
}

/** A folder in the sidebar tree. */
export interface TreeFolder {
  name: string;
  relPath: string;
  /** Holds folders of its own, so it can be expanded. */
  hasSubfolders: boolean;
}

/** A folder entry plus what the index knows about it. */
export interface ListedEntry extends Entry {
  title?: string | null;
  tags?: string[];
  favorite?: boolean;
  documentDate?: string | null;
  /** Who sent or issued it (#108). */
  sender?: string | null;
  /** The amount on it as a plain decimal ("1240.50"), and its currency code. */
  amount?: string | null;
  currency?: string | null;
  /** YYYY-MM-DD: to pay by, or valid until. */
  dueDate?: string | null;
  /** When it was marked done (#109): its due date is no longer overdue. */
  done?: string | null;
  /** #183: a PDF protected with a password. */
  protected?: boolean;
  /** #183: with the library's password; never sent as it is. */
  library?: boolean;
}

export interface Hit extends Entry {
  sourceId: string;
  title: string | null;
  tags: string[];
  documentDate: string | null;
  favorite: boolean;
  /** Body excerpt; matches wrapped in U+E000 … U+E001. */
  snippet: string | null;
  /** Who sent or issued it (#108). */
  sender?: string | null;
  /** The amount on it as a plain decimal ("1240.50"), and its currency code. */
  amount?: string | null;
  currency?: string | null;
  /** YYYY-MM-DD: to pay by, or valid until. */
  dueDate?: string | null;
  done?: string | null;
  /** #183: a PDF protected with a password. */
  protected?: boolean;
  /** #183: with the library's password; never sent as it is. */
  library?: boolean;
}

export interface TagCount {
  tag: string;
  count: number;
}

export interface Progress {
  active: boolean;
  done: number;
  total: number;
  current: string | null;
  pdfText: boolean;
  downloadDone: number;
  downloadTotal: number;
  /** Stopped with Stop in the status line (#78), until Resume or the next launch. */
  stopped: boolean;
  /** Pictures of online-only-to-be documents made in idle time (#62). */
  pictureDone: number;
  pictureTotal: number;
  /** Search by meaning (#114): texts with vectors, of all texts; 0 and 0 when off or done. */
  meaningDone: number;
  meaningTotal: number;
}

export interface IndexStats {
  documents: number;
  withText: number;
  withoutText: number;
  cloudOnlyUnindexed: number;
  favorites: number;
}

/** How several selected tags combine: documents with any of them, or all. */
export type TagMode = "any" | "all";

export interface SearchArgs {
  text?: string;
  sourceId?: string | null;
  tags?: string[];
  tagMode?: TagMode;
  favoritesOnly?: boolean;
  /** #103: dated from / to (YYYY-MM-DD), only these kinds, only in a folder
   * of `sourceId` (and below), and newest first instead of best match. */
  dateFrom?: string;
  dateTo?: string;
  kinds?: string[];
  folder?: string | null;
  byDate?: boolean;
  /** #108: only from these senders, and due from / to (YYYY-MM-DD). */
  senders?: string[];
  dueFrom?: string;
  dueTo?: string;
}

/** Library health (#113): its rows, and how many documents each has. */
export type HealthRow =
  | "noText"
  | "onlineUnknown"
  | "noDate"
  | "noTags"
  | "scannerNames"
  | "locked"
  | "unreadable"
  | "notEncrypted";
export type HealthCounts = Record<HealthRow, number>;

/** Duplicates (#111): the same bytes, the same text, or probably the same. */
export type DupKind = "sameFile" | "sameText" | "probably";
export interface DupGroup {
  kind: DupKind;
  docs: Hit[];
  /** Index into `docs` of the copy Rupert would keep. */
  keep: number;
  /** What makes them the same, whatever their names (Keep all remembers it). */
  key: string;
  /** Kept as they are (Keep all), with no copy added since. */
  kept: boolean;
}

/** Title, date and tags for Suggest details… (#113); null leaves one as it is. */
export interface Suggested {
  title: string | null;
  documentDate: string | null;
  tags: string[] | null;
}

/** Amounts added up for one currency (#108). */
export interface Total {
  currency: string | null;
  /** "1240.50" */
  amount: string;
  count: number;
}

/** A document's From, amount and due date (#108). */
export interface Details {
  sender: string | null;
  amount: string | null;
  currency: string | null;
  dueDate: string | null;
}

/** Read details… (#108): what a document has, and what its text shows. */
export interface DetailsProposal {
  current: Details;
  proposed: Details | null;
}

/** A folder marked as a favorite (kept in the folder's own `.rupert`). */
/** A folder kept encrypted (#183): what's filed or moved there in Rupert is
 * encrypted, and so are the folders inside it. */
export interface KeptFolder {
  sourceId: string;
  relPath: string;
}

/** What Keep Encrypted… on a folder would do. */
export interface FolderEncryption {
  /** The folder that keeps it encrypted: itself or one above it. */
  keptBy: string | null;
  /** It holds the inbox or is in it: it can't be kept encrypted. */
  inbox: boolean;
  /** The PDFs to encrypt now. */
  pdfs: DocPlace[];
  /** Online-only PDFs: listed in Library health until they're downloaded. */
  online: number;
  /** PDFs protected already. */
  protected: number;
  /** Other documents, which stay readable. */
  others: number;
}

export interface FavoriteFolder {
  sourceId: string;
  relPath: string;
  name: string;
  sourceName: string;
}

/** A tag manager edit: rename (several tags: merge) or delete. */
export interface TagEdit {
  from: string[];
  action: { kind: "rename"; to: string } | { kind: "delete" } | { kind: "add"; tags: string[] };
  /** Only these documents (#102); every document with the tags otherwise. */
  only?: { sourceId: string; relPath: string }[];
}

/** What a tag edit would change, by where each document keeps its details. */
export interface TagEditPreview {
  documents: number;
  inFile: number;
  sidecar: number;
  pending: number;
  download: number;
}

export interface TagEditReport {
  changed: number;
  failed: { path: string; error: string }[];
  /** What changed, document by document, for Undo (#104). */
  changes: TagChange[];
}

/** A document's tags before and after an edit. */
export interface TagChange {
  sourceId: string;
  relPath: string;
  before: string[];
  after: string[];
}

/** Something to put back where it was: Undo of a move or of File it (#104). */
export interface MoveBackItem {
  nowSourceId: string;
  nowRelPath: string;
  wasSourceId: string;
  wasRelPath: string;
}

/** A page of tags for the tag filter, and how many matched in all. */
export interface TagList {
  tags: TagCount[];
  matching: number;
}

export interface DirChange {
  sourceId: string;
  relDir: string;
}

export interface DocMeta {
  id: string | null;
  title: string | null;
  tags: string[];
  notes: string | null;
  /** YYYY-MM-DD, the date on the paper. */
  documentDate: string | null;
  favorite: boolean;
  /** Who sent or issued it (#108). */
  sender?: string | null;
  /** The amount on it as a plain decimal ("1240.50"), and its currency code. */
  amount?: string | null;
  currency?: string | null;
  /** YYYY-MM-DD: to pay by, or valid until. */
  dueDate?: string | null;
  /** How early it shows in Coming up (#109): a Lead code; null = the default from Settings. */
  remind?: Lead | null;
  /** YYYY-MM-DD it was marked done (paid, renewed, dealt with). */
  done?: string | null;
  /** "Remind me later": hidden from Coming up until this day. */
  snoozed?: string | null;
}

export type Storage = "embedded" | "sidecar" | "none";

export interface MetaRecord {
  meta: DocMeta;
  storage: Storage;
  note: string | null;
  /** #183: whether it's a PDF that needs a password, and whether Rupert has it. */
  protection: "none" | "locked" | "unlocked";
}

export interface MetaResponse {
  available: boolean;
  record: MetaRecord | null;
}

export interface FolderCount {
  path: string;
  count: number;
}

export interface RenamedFile {
  from: string;
  sourceId: string;
  relPath: string;
}

/** What a ScanSnap Home import would do (see rupert_core::scansnap). */
export interface ImportSummary {
  library: string;
  items: number;
  inTrash: number;
  withDetails: number;
  ready: number;
  dates: number;
  favorites: number;
  receipts: number;
  texts: number;
  onlineOnly: number;
  alreadySearchable: number;
  renamed: RenamedFile[];
  outsideSources: FolderCount[];
  notFound: string[];
}

export interface ImportProgress {
  done: number;
  total: number;
}

export interface ImportReport {
  embedded: number;
  sidecar: number;
  unchanged: number;
  failed: { sourceId: string; relPath: string; error: string }[];
}

export interface InboxLocation {
  sourceId: string;
  relPath: string;
}

export interface Settings {
  inbox: InboxLocation | null;
  ocr: boolean;
  suggestions: boolean;
  /** Local AI: a server (below) or Apple Intelligence. */
  localEngine: "server" | "apple";
  /** Local AI: an OpenAI-compatible server (LM Studio, Ollama, …). */
  localUrl: string;
  localModel: string | null;
  /** `{date}` and `{title}` are replaced. */
  /** Sending a PDF: include the notes kept inside it (off: a copy without them). */
  sendNotes: boolean;
  /** Print to Rupert (#101): the entry in the Print dialog's PDF menu / Send to. */
  printEntry: boolean;
  printEntryBookmark: string | null;
  namePattern: string;
  assistant: AssistantSettings;
  /** Desktop: look for a new version on GitHub now and then. */
  checkUpdates: boolean;
  /** Rupert's language ("en", "es"); null follows the system. */
  language: string | null;
  /** Reminders (#109): Coming up, notifications and the Dock badge. */
  reminders: ReminderSettings;
  /** Search by meaning (#114): searches also show related documents. */
  meaningSearch: boolean;
  /** The search results' one-time offer to turn it on was answered. */
  meaningOffered: boolean;
  /** Duplicate copies compares only PDFs (#221): the last choice in its window. */
  duplicatesOnlyPdfs: boolean;
}

/** Search by meaning (#114): the setting and its model, for Settings ▸ Search. */
export interface MeaningStatus {
  enabled: boolean;
  /** The model is on this computer. */
  installed: boolean;
  downloading: boolean;
  /** Bytes downloaded, of `size`. */
  done: number;
  size: number;
  error: string | null;
}

// MARK: Reminders (#109)

/** How early a document shows in Coming up before its due date. */
export type Lead = "0d" | "3d" | "1w" | "2w" | "1m" | "3m" | "6m" | "never";
export const LEADS: Lead[] = ["0d", "3d", "1w", "2w", "1m", "3m", "6m", "never"];

export interface ReminderSettings {
  /** The whole feature: off hides Coming up, Remind me / Done, notifications and the badge. */
  enabled: boolean;
  /** How early documents with an amount (bills) show up. */
  bills: Lead;
  /** How early everything else (passports, contracts, warranties) does. */
  other: Lead;
  notify: boolean;
  notifyKind: "summary" | "each";
  /** HH:MM, local time. */
  notifyTime: string;
  /** The count on the Dock icon (macOS). */
  dockBadge: boolean;
}

export type ReminderShow = "reminding" | "all" | "done";
export type ReminderGroup = "overdue" | "week" | "month" | "later" | "done";

export interface ReminderItem {
  sourceId: string;
  relPath: string;
  name: string;
  kind: FileKind;
  size: number;
  modifiedMs: number | null;
  cloud: CloudState;
  title: string | null;
  sender: string | null;
  amount: string | null;
  currency: string | null;
  dueDate: string;
  remind: Lead | null;
  done: string | null;
  snoozed: string | null;
  /** The lead in effect (its own or the default). */
  lead: Lead;
  /** Days from today to the due date (negative: overdue). */
  days: number;
  group: ReminderGroup;
}

export interface ReminderCounts {
  /** Overdue or due within 7 days: the sidebar and Dock badge. */
  soon: number;
  overdue: number;
  reminding: number;
}

export type NotifyPermission = "granted" | "denied" | "notDetermined" | "unavailable";

/** Which model the chat assistant uses. Keys live in the keychain. */
export type AssistantProvider = "local" | "anthropic" | "openai" | "chatgpt";

/** The ChatGPT plan sign-in (Settings ▸ Assistant). */
export interface ChatGptStatus {
  signedIn: boolean;
  email: string | null;
  /** Models the plan offers other apps (slug for the API, name to show). */
  models: { slug: string; displayName: string }[];
  /** Why the models couldn't be listed, if they couldn't. */
  problem: string | null;
}

export interface AssistantSettings {
  provider: AssistantProvider;
  /** Cloud model (Anthropic: empty means its default). */
  model: string | null;
  /** OpenAI-compatible service address (empty: OpenAI). */
  baseUrl: string | null;
  /** Claude through the `ant` command-line login instead of an API key. */
  anthropicCliLogin: boolean;
}

/** Whether Apple Intelligence can be used here. */
export interface AppleAiStatus {
  available: boolean;
  /** "notSupported": not a Mac, or built without it (don't offer it). */
  reason: string | null;
  contextSize: number;
  /** Why it can't be used, to show. */
  message: string | null;
}

/** Where a Local AI address points. */
export interface LocalAiPlace {
  reach: "thisComputer" | "localNetwork" | "elsewhere";
  host: string;
}

export interface AssistantInfo {
  /** Documents' details and text go to a cloud service. */
  cloud: boolean;
  label: string;
}

export interface AssistantStep {
  tool: string;
  summary: string;
}

/** Something the assistant asks the main window to show. */
export type AssistantAction =
  | { kind: "openFolder"; sourceId: string; relPath: string }
  | { kind: "showDocument"; sourceId: string; relPath: string }
  | { kind: "search"; text: string; tags: string[]; tagMode: TagMode; favoritesOnly: boolean }
  /** A saved search (#110); its words and tags for a window without saved searches. */
  | {
      kind: "savedSearch";
      sourceId: string;
      id: string;
      name: string;
      text: string;
      tags: string[];
      tagMode: TagMode;
      favoritesOnly: boolean;
    };

// MARK: Saved searches (#110)

/** A search kept under a name, with the source it's kept with (in its .rupert/searches.json). */
export interface SavedSearch {
  sourceId: string;
  /** Empty for a new one. */
  id: string;
  name: string;
  text: string;
  tags: string[];
  tagMode: TagMode;
  favorites: boolean;
  date?: { kind: "thisYear" } | { kind: "lastYear" } | { kind: "range"; from: string; to: string } | null;
  kind?: string | null;
  from?: string | null;
  due?: "upcoming" | "past" | null;
  /** Only its source, or a folder in it (`folder`); none: every source. */
  scope?: "source" | "folder" | null;
  folder?: string | null;
  newest: boolean;
}

// Export… (#107)
export type DocPlace = { sourceId: string; relPath: string };

/** #183: how PDFs are sent or exported; null is as they are. */
export type Protect = "unprotected" | { password: string };

export interface SendInfo {
  /** Protected PDFs that can go with another password, or without one. */
  protected: number;
  /** Those with the library's password: never sent as they are. */
  library: number;
  /** Documents that aren't PDFs and can't have a password. */
  others: number;
  /** PDFs whose password Rupert doesn't know: they keep it. */
  locked: number;
}

export interface ExportPlan {
  documents: number;
  size: number;
  /** Online-only documents, which copying downloads. */
  online: number;
  /** Notes go along by default as Share… sends them (Settings). */
  includeNotes: boolean;
  send: SendInfo;
}

export interface ExportOptions {
  format: "zip" | "folder";
  includeNotes: boolean;
  protect: Protect | null;
}

export interface ExportDone {
  path: string;
  copied: number;
  failed: [string, string][];
}

export interface ExportProgress {
  done: number;
  total: number;
  name: string;
  downloading: boolean;
}

export function onExportProgress(handler: (p: ExportProgress) => void): Promise<UnlistenFn> {
  return listen<ExportProgress>("export-progress", (e) => handler(e.payload));
}

/** A page an answer cites ("[Lease 2024, p. 3]", #106). */
export interface Citation {
  /** As written in the answer. */
  text: string;
  sourceId: string;
  relPath: string;
  /** 0-based. */
  page: number;
  /** The line on that page to highlight. */
  passage: string | null;
}

/** Where words are on a page (#106): rectangles `[x, y, width, height]` in
 * fractions of the page as shown, from the top left. */
export interface FoundHit {
  page: number;
  rects: [number, number, number, number][];
}

export interface AssistantReply {
  text: string;
  steps: AssistantStep[];
  actions: AssistantAction[];
  citations: Citation[];
  model: string;
  cloud: boolean;
  /** Stopped by the user: nothing was answered or shown. */
  stopped: boolean;
}

export interface FolderChoice {
  sourceId: string;
  dir: string;
  /** "Source/dir" */
  label: string;
}

export interface Suggestion {
  title: string | null;
  documentDate: string | null;
  tags: string[];
  folder: string | null;
  reason: string | null;
  model: string;
  /** Who sent or issued it (#108). */
  sender?: string | null;
  /** The amount on it as a plain decimal ("1240.50"), and its currency code. */
  amount?: string | null;
  currency?: string | null;
  /** YYYY-MM-DD: to pay by, or valid until. */
  dueDate?: string | null;
}

export type Stage = "waiting" | "recognizing" | "suggesting" | "ready";

export interface IntakeItem {
  sourceId: string;
  relPath: string;
  name: string;
  size: number;
  modifiedMs: number | null;
  cloud: CloudState;
  stage: Stage;
  progress: [number, number] | null;
  ocr: string | null;
  suggestion: Suggestion | null;
  suggestedFolder: FolderChoice | null;
  folders: FolderChoice[];
  note: string | null;
  /** #112: whether the suggestion agrees with how similar documents were filed, and why. */
  confidence: {
    sure: boolean;
    reason: string;
    learnedFrom: { title: string; folder: string; tags: string[] }[];
  } | null;
  /** #183: a protected PDF whose password Rupert doesn't know. */
  locked: boolean;
}

export interface Filing {
  title: string | null;
  documentDate: string | null;
  tags: string[];
  notes: string | null;
  favorite: boolean;
  /** Who sent or issued it (#108). */
  sender?: string | null;
  /** The amount on it as a plain decimal ("1240.50"), and its currency code. */
  amount?: string | null;
  currency?: string | null;
  /** YYYY-MM-DD: to pay by, or valid until. */
  dueDate?: string | null;
  destSourceId: string;
  destDir: string;
  fileName: string;
}

export interface Filed {
  sourceId: string;
  relPath: string;
}

export interface AppInfo {
  name: string;
  version: string;
  coreVersion: string;
  os: string;
  arch: string;
  /** "direct" (GitHub installers, self-updating) or "app-store". */
  edition: "direct" | "app-store";
}

export const api = {
  appInfo: () => invoke<AppInfo>("app_info"),
  listSources: () => invoke<Source[]>("list_sources"),
  refreshSources: () => invoke<Source[]>("refresh_sources"),
  addSource: (path: string) => invoke<Source>("add_source", { path }),
  /** Picks an unavailable source's folder again (moved, or access lost). */
  relocateSource: (id: string, path: string) => invoke<Source>("relocate_source", { id, path }),
  removeSource: (id: string) => invoke<void>("remove_source", { id }),
  updateSource: (
    id: string,
    changes: { name?: string; showAllTypes?: boolean; downloadOnlineOnly?: boolean; offline?: boolean },
  ) =>
    invoke<Source>("update_source", { id, ...changes }),
  listDir: (sourceId: string, relPath: string) =>
    invoke<ListedEntry[]>("list_dir", { sourceId, relPath }),
  /** The folders inside a folder, for the sidebar tree. */
  listFolders: (sourceId: string, relPath: string) => invoke<TreeFolder[]>("list_folders", { sourceId, relPath }),
  openEntry: (sourceId: string, relPath: string) =>
    invoke<void>("open_entry", { sourceId, relPath }),
  /** Moves a document (with its sidecar) or a folder to the Trash / Recycle Bin. */
  trashEntry: (sourceId: string, relPath: string) => invoke<void>("trash_entry", { sourceId, relPath }),
  /** Moves a document (with its details) or a folder into `destDir` of
   * `destSourceId`; resolves to its new path there. */
  moveEntry: (sourceId: string, relPath: string, destSourceId: string, destDir: string) =>
    keptEncrypted(() => invoke<string>("move_entry", { sourceId, relPath, destSourceId, destDir })),
  /** Copies a file dropped from another app into a folder, keeping its name. Resolves to its path. */
  copyIn: async (sourceId: string, destDir: string, file: File) => {
    const into = { sourceId, destDir, name: file.name, modifiedMs: file.lastModified || null };
    // Headers are ASCII: escape everything else the JSON way.
    const header = JSON.stringify(into).replace(/[\u007f-￿]/g, (c) => "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0"));
    const body = new Uint8Array(await file.arrayBuffer());
    return keptEncrypted(() => invoke<string>("copy_in", body, { headers: { "rupert-copy": header } }));
  },
  // Import into Inbox (#122)
  /** What chosen files and folders bring in. */
  inboxImportPlan: (paths: string[]) => invoke<ImportPlan>("inbox_import_plan", { paths }),
  /** Copies one document into the inbox, unless it's already in the library. */
  inboxImportFile: (path: string) => invoke<Imported>("inbox_import_file", { path }),
  /** The same for a file dropped on the Import window (its contents). */
  inboxImportDropped: async (file: File) => {
    const header = JSON.stringify({ name: file.name, modifiedMs: file.lastModified || null }).replace(
      /[\u007f-\uffff]/g,
      (c) => "\\u" + c.charCodeAt(0).toString(16).padStart(4, "0"),
    );
    return invoke<Imported>("inbox_import_dropped", new Uint8Array(await file.arrayBuffer()), {
      headers: { "rupert-import": header },
    });
  },
  /** A Markdown file's text (its first `limit` bytes if given); null when it's online-only. */
  readMarkdown: (sourceId: string, relPath: string, limit?: number) =>
    invoke<string | null>("read_markdown", { sourceId, relPath, limit: limit ?? null }),
  /** Pages in a document (1 for non-PDFs); null for online-only files. */
  pageCount: (sourceId: string, relPath: string) => invoke<number | null>("page_count", { sourceId, relPath }),
  revealEntry: (sourceId: string, relPath: string) =>
    invoke<void>("reveal_entry", { sourceId, relPath }),
  /** #183: opens a protected PDF and keeps its password; how many documents it opened. */
  unlockDocument: (sourceId: string, relPath: string, password: string) =>
    invoke<number>("unlock_document", { sourceId, relPath, password }),
  pdfPasswordsCount: () => invoke<number>("pdf_passwords_count"),
  /** The library's password: encrypts the documents the user chooses. */
  libraryPasswordSet: () => invoke<boolean>("library_password_set"),
  libraryPasswordShow: () => invoke<string | null>("library_password_show"),
  /** A new one to show and write down; nothing keeps it yet. */
  libraryPasswordNew: () => invoke<string>("library_password_new"),
  /** Keeps it; how many locked documents it opened. */
  libraryPasswordKeep: (words: string) => invoke<number>("library_password_keep", { words }),
  printRecoverySheet: () => invoke<void>("print_recovery_sheet"),
  /** Encrypts documents with the library's password, or removes protection. */
  encryptDocuments: (docs: DocPlace[], remove: boolean) =>
    invoke<{ done: number; failed: [string, string][]; stopped: boolean }>("encrypt_documents", { docs, remove }),
  encryptStop: () => invoke<void>("encrypt_stop"),
  encryptedFolders: () => invoke<KeptFolder[]>("encrypted_folders"),
  folderEncryption: (sourceId: string, relDir: string) =>
    invoke<FolderEncryption>("folder_encryption", { sourceId, relDir }),
  /** Keeps a folder encrypted, or stops (what's there stays as it is). */
  setFolderEncrypted: (sourceId: string, relDir: string, on: boolean) =>
    invoke<void>("set_folder_encrypted", { sourceId, relDir, on }),
  forgetPdfPasswords: () => invoke<void>("forget_pdf_passwords"),
  readMeta: (sourceId: string, relPath: string, allowDownload = false) =>
    invoke<MetaResponse>("read_meta", { sourceId, relPath, allowDownload }),
  writeMeta: (sourceId: string, relPath: string, meta: DocMeta) =>
    invoke<MetaRecord>("write_meta", { sourceId, relPath, meta }),
  /** Stars or unstars a document at once (an online-only PDF is downloaded only to unstar it). */
  setFavorite: (sourceId: string, relPath: string, favorite: boolean) =>
    invoke<DocMeta>("set_favorite", { sourceId, relPath, favorite }),
  /** Downloads an online-only document; Rupert then reads it. */
  downloadFile: (sourceId: string, relPath: string) => invoke<void>("download_file", { sourceId, relPath }),
  search: (query: SearchArgs) => invoke<Hit[]>("search", { query }),
  /** Every match's amount added up per currency (#108), not just the 300 shown. */
  searchTotals: (query: SearchArgs) => invoke<Total[]>("search_totals", { query }),
  /** Every document a search finds, as keys: Coming up and Library health narrow to these. */
  searchKeys: (query: SearchArgs) => invoke<DocPlace[]>("search_keys", { query }),
  /** Documents close in meaning to a search that its words didn't find (#114); empty while that's off. */
  searchRelated: (query: SearchArgs, shown: { sourceId: string; relPath: string }[]) =>
    invoke<Hit[]>("search_related", { query, shown }),
  meaningStatus: () => invoke<MeaningStatus>("meaning_status"),
  /** Tries the model's download again after it failed. */
  retryMeaningDownload: () => invoke<void>("retry_meaning_download"),
  /** Whether the inbox folder stays on this computer (#144); null where Rupert can't tell. */
  inboxKeptDownloaded: () => invoke<boolean | null>("inbox_kept_downloaded"),
  /** Sets the inbox folder to stay on this computer (Windows, OneDrive or Dropbox). */
  keepInboxDownloaded: () => invoke<boolean>("keep_inbox_downloaded"),
  /** Library health (#113): counts per row, in one source or all. */
  healthCounts: (sourceId: string | null) => invoke<HealthCounts>("health_counts", { sourceId }),
  healthDocs: (row: HealthRow, sourceId: string | null) => invoke<Hit[]>("health_docs", { row, sourceId }),
  savedSearches: () => invoke<SavedSearch[]>("saved_searches"),
  /** Saves with `sourceId`; `wasIn` is the source it was kept with before, if another. */
  saveSearch: (s: SavedSearch, wasIn: string | null = null) => {
    const { sourceId, ...search } = s;
    return invoke<SavedSearch>("save_search", { sourceId, search, wasIn });
  },
  removeSavedSearch: (sourceId: string, id: string) => invoke<void>("remove_saved_search", { sourceId, id }),
  /** Coming up (#109): documents with a due date, and the counts for the badge. */
  remindersList: (show: ReminderShow) =>
    invoke<{ items: ReminderItem[]; counts: ReminderCounts }>("reminders_list", { show }),
  remindersCounts: () => invoke<ReminderCounts>("reminders_counts"),
  /** Marks a document done (today) or not; saved in the document. */
  remindersSetDone: (sourceId: string, relPath: string, done: boolean) =>
    invoke<DocMeta>("reminders_set_done", { sourceId, relPath, done }),
  /** "Remind me later": hides it for `days` days (null shows it again). */
  remindersSnooze: (sourceId: string, relPath: string, days: number | null) =>
    invoke<DocMeta>("reminders_snooze", { sourceId, relPath, days }),
  /** Opens a calendar event (.ics) with the due date and its reminder. */
  remindersAddToCalendar: (sourceId: string, relPath: string) =>
    invoke<void>("reminders_add_to_calendar", { sourceId, relPath }),
  /** What a notification asked to show, if it launched Rupert. */
  remindersTakeShown: () => invoke<{ sourceId: string | null; relPath: string | null } | null>("reminders_take_shown"),
  notificationsPermission: () => invoke<NotifyPermission>("notifications_permission"),
  notificationsRequest: () => invoke<NotifyPermission>("notifications_request"),
  notificationsOpenSettings: () => invoke<void>("notifications_open_settings"),
  /** Stops the duplicate search or text recognition after the current file. */
  healthStop: () => invoke<void>("health_stop"),
  /** With `onlyPdfs` (#221), other files are left out. */
  duplicatesFind: (sourceId: string | null, onlyPdfs: boolean) => invoke<DupGroup[]>("duplicates_find", { sourceId, onlyPdfs }),
  /** Keep all: remembers a group of acceptable duplicates (in its source's .rupert); false undoes it. */
  duplicatesKeep: (sourceId: string, key: string, copies: number, keep: boolean) =>
    invoke<void>("duplicates_keep", { sourceId, key, copies, keep }),
  duplicatesKeptCount: (sourceId: string) => invoke<number>("duplicates_kept_count", { sourceId }),
  duplicatesReset: (sourceId: string) => invoke<void>("duplicates_reset", { sourceId }),
  /** The copies to keep and the ones to move to the Trash (after taking their tags and notes). */
  duplicatesClear: (groups: { keep: DocPlace; others: DocPlace[] }[]) =>
    invoke<{ trashed: number; failed: [string, string][] }>("duplicates_clear", { groups }),
  /** Recognizes text in place (a text layer in PDFs). */
  healthRecognize: (docs: DocPlace[]) =>
    invoke<{ done: number; nothing: number; failed: [string, string][] }>("health_recognize", { docs }),
  suggestPropose: (sourceId: string, relPath: string) =>
    invoke<{ current: Suggested; proposed: Suggested | null }>("suggest_propose", { sourceId, relPath }),
  suggestApply: (items: (DocPlace & { suggested: Suggested })[]) =>
    invoke<{ done: number; failed: [string, string][] }>("suggest_apply", { items }),
  /** Senders for the From filter (#108). */
  listSenders: (filter = "") => invoke<TagCount[]>("list_senders", { filter }),
  /** Read details… (#108): one document's details from its indexed text. */
  detailsPropose: (sourceId: string, relPath: string) =>
    invoke<DetailsProposal>("details_propose", { sourceId, relPath }),
  detailsApply: (items: (DocPlace & { details: Details })[]) =>
    invoke<{ done: number; failed: [string, string][] }>("details_apply", { items }),
  /** Where words (or, with `phrase`, a passage) are on a local PDF's pages (#106). */
  findInDocument: (sourceId: string, relPath: string, text: string, phrase = false) =>
    invoke<FoundHit[]>("find_in_document", { sourceId, relPath, text, phrase }),
  /** Every indexed document in a folder and its subfolders (Export folder…). */
  exportFolderDocs: (sourceId: string, relPath: string) =>
    invoke<DocPlace[]>("export_folder_docs", { sourceId, relPath }),
  exportPlan: (docs: DocPlace[]) => invoke<ExportPlan>("export_plan", { docs }),
  /** Copies `docs` into `dest` (a new folder or a zip) with a list headed `title`. */
  exportRun: (docs: DocPlace[], options: ExportOptions, dest: string, title: string) =>
    invoke<ExportDone>("export_run", { docs, options, dest, title }),
  exportCancel: () => invoke<void>("export_cancel"),
  /** Show in Finder / File Explorer for an export. */
  exportReveal: (path: string) => invoke<void>("export_reveal", { path }),
  /** Share… for a file Rupert made (an exported zip). */
  shareFile: (path: string, at: ShareAt) => invoke<void>("share_file", { path, at }),
  /** Quick open (#105): documents by title or file name, best first. */
  quickFind: (text: string) => invoke<Hit[]>("quick_find", { text }),
  /** These documents' indexed details, in order, without any no longer indexed. */
  documentsInfo: (docs: { sourceId: string; relPath: string }[]) => invoke<Hit[]>("documents_info", { docs }),
  listTags: () => invoke<TagCount[]>("list_tags"),
  /** Tags matching `filter`, best first, without the selected ones (with
   * "all", only those that occur together with the selection). */
  tagSuggestions: (filter: string, selected: string[], mode: TagMode, limit: number) =>
    invoke<TagList>("tag_suggestions", { filter, selected, mode, limit }),
  assistantInfo: () => invoke<AssistantInfo>("assistant_info"),
  assistantSend: (text: string) => invoke<AssistantReply>("assistant_send", { text }),
  assistantReset: () => invoke<void>("assistant_reset"),
  assistantCancel: () => invoke<void>("assistant_cancel"),
  /** Opens the help window, at a section of it if given. */
  openHelp: (section?: string) => invoke<void>("open_help", { section: section ?? null }),
  /** Opens the Settings window (#80) at a tab: "general", "library", "inbox",
   * "text", "local-ai", "assistant", or "updates" (General, checking now). */
  openSettings: (tab?: string) => invoke<void>("open_settings", { tab: tab ?? null }),
  assistantSetKey: (provider: AssistantProvider, key: string | null) =>
    invoke<void>("assistant_set_key", { provider, key }),
  assistantHasKey: (provider: AssistantProvider) => invoke<boolean>("assistant_has_key", { provider }),
  assistantCliStatus: () => invoke<{ installed: boolean; signedIn: boolean }>("assistant_cli_status"),
  assistantCliLogin: () => invoke<void>("assistant_cli_login"),
  chatgptStatus: () => invoke<ChatGptStatus>("chatgpt_status"),
  chatgptSignIn: () => invoke<ChatGptStatus>("chatgpt_sign_in"),
  chatgptSignOut: () => invoke<void>("chatgpt_sign_out"),
  favoriteFolders: () => invoke<FavoriteFolder[]>("favorite_folders"),
  folderFavorite: (sourceId: string, relPath: string) => invoke<boolean>("folder_favorite", { sourceId, relPath }),
  setFolderFavorite: (sourceId: string, relPath: string, favorite: boolean) =>
    invoke<void>("set_folder_favorite", { sourceId, relPath, favorite }),
  tagEditPreview: (edit: TagEdit) => invoke<TagEditPreview>("tag_edit_preview", { edit }),
  tagEditApply: (edit: TagEdit) => invoke<TagEditReport>("tag_edit_apply", { edit }),
  /** Undo (#104): tags back as they were, where they're still as the edit left them. */
  tagUndo: (changes: TagChange[]) => invoke<TagEditReport>("tag_undo", { changes }),
  /** Undo (#104): items back to their old place and name, if they're still where Rupert left them. */
  moveBack: (items: MoveBackItem[]) =>
    invoke<{ done: number; failed: { path: string; error: string }[] }>("move_back", { items }),
  /** Edit ▸ Undo's title on the Mac ("Undo Move of 3 Documents"); null for plain "Undo". */
  setUndoLabel: (label: string | null) => invoke<void>("set_undo_label", { label }),
  /** View ▸ Hide/Show Page Preview's title (the Mac's menu). */
  setPreviewMenu: (shown: boolean) => invoke<void>("set_preview_menu", { shown }),
  indexStatus: () => invoke<{ stats: IndexStats; progress: Progress }>("index_status"),
  stopIndexing: () => invoke<void>("stop_indexing"),
  resumeIndexing: () => invoke<void>("resume_indexing"),
  indexFolder: (sourceId: string, relPath: string) => invoke<void>("index_folder", { sourceId, relPath }),
  /** Starts the system's drag of documents out of the window (#84). */
  dragOut: (
    sourceId: string,
    relPaths: string[],
    start: { clientX: number; clientY: number; screenX: number; screenY: number },
  ) => invoke<void>("drag_out", { sourceId, relPaths, start }),
  /** A sharp picture of a page for the page viewer: a data: URL, or null. */
  pageImage: (sourceId: string, relPath: string, page: number, side: number) =>
    invoke<string | null>("page_image", { sourceId, relPath, page, side }),
  /** Makes a folder inside `parent`; resolves to its path (#63). */
  createFolder: (sourceId: string, parent: string, name: string) =>
    invoke<string>("create_folder", { sourceId, parent, name }),
  /** Renames a document or folder in place; resolves to its new path (#65). */
  renameEntry: (sourceId: string, relPath: string, newName: string) =>
    invoke<string>("rename_entry", { sourceId, relPath, newName }),
  /** Turns Print to Rupert on or off; resolves to the settings as saved. */
  setPrintEntry: (on: boolean) => invoke<Settings>("set_print_entry", { on }),
  // Share… and Email… (#69)
  /** Share… and Email… for several documents at once (#102): one share, one email. */
  shareDocuments: (docs: { sourceId: string; relPath: string; name?: string | null }[], at: ShareAt, protect: Protect | null) =>
    invoke<void>("share_documents", { docs, at, protect }),
  emailDocuments: (docs: { sourceId: string; relPath: string; name?: string | null }[], protect: Protect | null) =>
    invoke<void>("email_documents", { docs, protect }),
  /** #183: what matters about protected PDFs before documents are sent. */
  sendInfo: (docs: { sourceId: string; relPath: string }[]) => invoke<SendInfo>("send_info", { docs }),
  /** A password for one send: four words. */
  sendPasswordNew: () => invoke<string>("send_password_new"),
  /** Drops a send that's waiting for an online-only document to download. */
  shareCancel: () => invoke<void>("share_cancel"),
  // Rename documents… (#64)
  /** A folder's documents, with names from the name pattern; `ai`: whether
   * Local AI can propose names. */
  renameRows: (sourceId: string, relDir: string) =>
    invoke<{ rows: RenameRow[]; ai: boolean }>("rename_rows", { sourceId, relDir }),
  /** The names documents would really get (taken → " (2)", not allowed, unchanged). */
  renameCheck: (sourceId: string, relDir: string, planned: { relPath: string; stem: string }[]) =>
    invoke<RenameChecked[]>("rename_check", { sourceId, relDir, planned }),
  /** Names "the same way" as the typed ones, if they're a pattern of
   * details; null when they aren't. */
  renameSameWay: (typed: { details: RenameDetails; name: string }[], targets: RenameDetails[]) =>
    invoke<(string | null)[] | null>("rename_same_way", { typed, targets }),
  /** Starts Local AI's proposals; they arrive with `onRenameProposal`. Resolves to the job's number. */
  renamePropose: (
    sourceId: string,
    instruction: string,
    examples: { details: RenameDetails; name: string }[],
    relPaths: string[],
  ) => invoke<number>("rename_propose", { sourceId, instruction, examples, relPaths }),
  renameStop: () => invoke<void>("rename_stop"),
  renameApply: (sourceId: string, steps: { relPath: string; name: string }[], setTitle: boolean) =>
    invoke<RenameOutcome>("rename_apply", { sourceId, steps, setTitle }),
  renameUndo: (sourceId: string, renamed: Renamed[]) => invoke<RenameOutcome>("rename_undo", { sourceId, renamed }),
  scansnapLibrary: () => invoke<string | null>("scansnap_library"),
  scansnapPlan: (library: string) => invoke<ImportSummary>("scansnap_plan", { library }),
  scansnapApply: () => invoke<void>("scansnap_apply"),
  getSettings: () => invoke<Settings>("get_settings"),
  setSettings: (settings: Settings) => invoke<Settings>("set_settings", { settings }),
  ocrEngine: () => invoke<string | null>("ocr_engine"),
  lmModels: (url: string) => invoke<string[]>("lm_models", { url }),
  localAiPlace: (url: string) => invoke<LocalAiPlace>("local_ai_place", { url }),
  appleAiStatus: () => invoke<AppleAiStatus>("apple_ai_status"),
  inboxItems: () => invoke<IntakeItem[]>("inbox_items"),
  /** Inbox items whose name or recognized text match `text` (relative paths). */
  inboxSearch: (text: string) => invoke<string[]>("inbox_search", { text }),
  inboxRefresh: () => invoke<void>("inbox_refresh"),
  inboxRedo: (relPath: string) => invoke<void>("inbox_redo", { relPath }),
  allFolders: () => invoke<FolderChoice[]>("all_folders"),
  fileDocument: (sourceId: string, relPath: string, filing: Filing) =>
    keptEncrypted(() => invoke<Filed>("file_document", { sourceId, relPath, filing })),
  /** A QR code as SVG; null if the text is too long for one. */
  qrSvg: (text: string) => invoke<string | null>("qr_svg", { text }),
  /** macOS: the Continuity Camera menu (nearby iPhones' Scan Documents)
   * at a point of the page (a button's bottom left). */
  continuityMenu: (x: number, y: number) => invoke<void>("continuity_menu", { x, y }),
  preview: (sourceId: string, relPath: string, page = 0) =>
    invoke<string | null>("preview", { sourceId, relPath, page }),
};

export function onIntakeChanged(handler: () => void): Promise<UnlistenFn> {
  return listen("intake-changed", () => handler());
}

/** Where on the page the share menu opens. */
export type ShareAt = { x: number; y: number; width?: number; height?: number };

/** Where a button is, for the share menu to open beside it. */
export function atElement(el: Element): ShareAt {
  const r = el.getBoundingClientRect();
  return { x: r.left, y: r.top, width: r.width, height: r.height };
}

/** While an online-only document downloads to be sent: its name; then null. */
export function onShareProgress(handler: (downloading: string | null) => void): Promise<UnlistenFn> {
  return listen<{ downloading: string | null }>("share-progress", (e) => handler(e.payload.downloading));
}

export interface ImportChosen {
  path: string;
  name: string;
  isDir: boolean;
  documents: number;
}

export interface ImportPlan {
  chosen: ImportChosen[];
  files: string[];
  leftOut: number;
}

export type Imported =
  | { kind: "copied"; relPath: string }
  | { kind: "duplicate"; sourceId: string; relPath: string }
  | { kind: "leftOut" };

/** File ▸ Import into Inbox… (macOS menu). */
export function onMenuImportInbox(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-import-inbox", () => handler());
}

export interface RenameRow {
  relPath: string;
  name: string;
  stem: string;
  /** With its dot (".pdf"), or "". */
  ext: string;
  title: string | null;
  documentDate: string | null;
  tags: string[];
  cloud: CloudState;
  kind: FileKind | null;
  size: number;
  modifiedMs: number | null;
  hasText: boolean;
  patternName: string | null;
}

export interface RenameDetails {
  stem: string;
  title: string | null;
  documentDate: string | null;
  tags: string[];
}

export type RenameProblem = { kind: "unchanged" } | { kind: "taken" } | { kind: "invalid"; message: string };

export interface RenameChecked {
  relPath: string;
  /** The full new name, with extension (and " (2)" if needed). */
  name: string;
  problem: RenameProblem | null;
}

export interface Renamed {
  from: string;
  to: string;
  titleChanged: boolean;
  oldTitle: string | null;
}

export interface RenameOutcome {
  renamed: Renamed[];
  failed: { relPath: string; message: string }[];
}

export interface RenameProposal {
  job: number;
  relPath: string;
  name: string | null;
  error: string | null;
}

export function onRenameProposal(handler: (p: RenameProposal) => void): Promise<UnlistenFn> {
  return listen<RenameProposal>("rename-proposal", (e) => handler(e.payload));
}

export function onRenameProposalsDone(handler: (d: { job: number; stopped: boolean }) => void): Promise<UnlistenFn> {
  return listen<{ job: number; stopped: boolean }>("rename-proposals-done", (e) => handler(e.payload));
}

/** A Continuity Camera scan arrived in the inbox (`name`), or couldn't be
 * saved (`error`). macOS. */
export function onContinuityScan(handler: (r: { name: string | null; error: string | null }) => void): Promise<UnlistenFn> {
  return listen<{ name: string | null; error: string | null }>("continuity-scan", (e) => handler(e.payload));
}

/** File ▸ Quick Open… (macOS menu, #105). */
export function onMenuQuickOpen(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-quick-open", () => handler());
}

/** Library health's long fixes (#113): `{ done, total, name }`. */
export function onRemindersShow(
  handler: (t: { sourceId: string | null; relPath: string | null }) => void,
): Promise<UnlistenFn> {
  return listen<{ sourceId: string | null; relPath: string | null }>("reminders-show", (e) => handler(e.payload));
}

export function onHealthProgress(handler: (p: { done: number; total: number; name: string }) => void): Promise<UnlistenFn> {
  return listen<{ done: number; total: number; name: string }>("health-progress", (e) => handler(e.payload));
}

/** View ▸ Hide/Show Page Preview (#127). */
export function onMenuTogglePreview(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-toggle-preview", () => handler());
}

/** Edit ▸ Undo (macOS menu). */
export function onMenuUndo(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-undo", () => handler());
}

/** Settings were saved, in any window. */
export function onSettingsChanged(handler: (s: Settings) => void): Promise<UnlistenFn> {
  return listen<Settings>("settings-changed", (e) => handler(e.payload));
}

/** Search by meaning's model is downloading, arrived, or failed (#114). */
export function onMeaningStatus(handler: (s: MeaningStatus) => void): Promise<UnlistenFn> {
  return listen<MeaningStatus>("meaning-status", (e) => handler(e.payload));
}

/** Sources were added, removed, renamed or changed, in any window. */
export function onSourcesChanged(handler: () => void): Promise<UnlistenFn> {
  return listen("sources-changed", () => handler());
}

/** The Settings window is asked to show a tab. */
export function onSettingsShow(handler: (tab: string) => void): Promise<UnlistenFn> {
  return listen<string>("settings-show", (e) => handler(e.payload));
}

export function onMenuSettings(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-settings", () => handler());
}

export function onMenuCheckUpdates(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-check-updates", () => handler());
}

/** The file name (without extension) from the naming pattern. */
export function fileNameFor(pattern: string, date: string | null, title: string): string {
  return pattern
    .replace("{date}", date ?? "")
    .replace("{title}", title)
    .split(/\s+/)
    .filter(Boolean)
    .join(" ")
    .replace(/^[\s_-]+|[\s_-]+$/g, "");
}

export function onImportProgress(handler: (p: ImportProgress) => void): Promise<UnlistenFn> {
  return listen<ImportProgress>("import-progress", (e) => handler(e.payload));
}

export function onMenuImport(handler: () => void): Promise<UnlistenFn> {
  return listen("menu-import-scansnap", () => handler());
}

export function onImportDone(handler: (r: ImportReport) => void): Promise<UnlistenFn> {
  return listen<ImportReport>("import-done", (e) => handler(e.payload));
}

export function onIndexProgress(handler: (p: Progress) => void): Promise<UnlistenFn> {
  return listen<Progress>("index-progress", (e) => handler(e.payload));
}

/** #183: how far Encrypt… or Remove Encryption… is. */
export function onEncryptProgress(handler: (p: { done: number; total: number; name: string }) => void): Promise<UnlistenFn> {
  return listen<{ done: number; total: number; name: string }>("encrypt-progress", (e) => handler(e.payload));
}

/** #183: PDFs filed or moved into a folder kept encrypted that couldn't be
 * encrypted (signed ones), with why. */
export function onKeptEncryptedFailed(handler: (failed: { name: string; why: string }[]) => void): Promise<UnlistenFn> {
  return listen<{ name: string; why: string }[]>("kept-encrypted-failed", (e) => handler(e.payload));
}

// MARK: Folders kept encrypted without the library's password

/** Said by filing, moving or copying a PDF into a folder kept encrypted on
 * a computer without the library's password. */
const LIBRARY_PASSWORD_NEEDED = "rupert:library-password-needed";
let askLibraryPassword: (() => Promise<boolean>) | null = null;
let declinedAt = 0;

/** The window's way to ask for the six words: resolves to whether this
 * computer has the library's password now. */
export function onLibraryPasswordNeeded(ask: () => Promise<boolean>) {
  askLibraryPassword = ask;
}

/** Runs `call`; if it needs the library's password, asks for it once and
 * tries again. A "no" holds for the rest of a batch (a few seconds). */
async function keptEncrypted<T>(call: () => Promise<T>): Promise<T> {
  try {
    return await call();
  } catch (e) {
    if (String(e) !== LIBRARY_PASSWORD_NEEDED) throw e;
    const recent = Date.now() - declinedAt < 5000;
    if (recent || !askLibraryPassword || !(await askLibraryPassword())) {
      declinedAt = Date.now();
      throw m.keptEncrypted.needsPassword;
    }
    return await call();
  }
}

/** #183: Rupert learned a PDF's password, or forgot them all. */
export function onPasswordsChanged(handler: () => void): Promise<UnlistenFn> {
  return listen("pdf-passwords-changed", () => handler());
}

export function onIndexChanged(handler: () => void): Promise<UnlistenFn> {
  return listen("index-changed", () => handler());
}

/** Splits a snippet into plain and highlighted runs. */
export function snippetParts(snippet: string): { text: string; hit: boolean }[] {
  const parts: { text: string; hit: boolean }[] = [];
  let hit = false;
  let buf = "";
  for (const ch of snippet) {
    if (ch === "\uE000" || ch === "\uE001") {
      if (buf) parts.push({ text: buf, hit });
      buf = "";
      hit = ch === "\uE000";
    } else buf += ch;
  }
  if (buf) parts.push({ text: buf, hit });
  return parts;
}

export function onDirChanged(handler: (changes: DirChange[]) => void): Promise<UnlistenFn> {
  return listen<DirChange[]>("dir-changed", (e) => handler(e.payload));
}

export function providerLabel(provider: Provider): string {
  const names: Record<Provider, string> = {
    local: m.places.thisComputer,
    icloud: "iCloud Drive",
    onedrive: "OneDrive",
    googledrive: "Google Drive",
    dropbox: "Dropbox",
  };
  return names[provider];
}

/** Which build someone runs, for support: "GitHub" (installers from
 * GitHub releases), "App Store", or "development" (run from the source). */
export function editionLabel(info: AppInfo | null): string {
  if (import.meta.env.DEV) return m.main.development;
  return info?.edition === "app-store" ? "App Store" : "GitHub";
}

export function revealLabel(os: string | undefined): string {
  if (os === "macos") return m.places.showInFinder;
  if (os === "windows") return m.places.showInExplorer;
  return m.places.showInFiles;
}

export const onTagEditProgress = (f: (p: { done: number; total: number }) => void): Promise<UnlistenFn> =>
  listen<{ done: number; total: number }>("tag-edit-progress", (e) => f(e.payload));

export const onAssistantStep = (f: (step: AssistantStep) => void): Promise<UnlistenFn> =>
  listen<AssistantStep>("assistant-step", (e) => f(e.payload));
