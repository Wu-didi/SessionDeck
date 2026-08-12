export type GitMetadata = {
  branch?: string | null;
  sha?: string | null;
  originUrl?: string | null;
};

export type CodexSession = {
  id: string;
  name?: string | null;
  preview?: string | null;
  cwd?: string | null;
  createdAt?: number | null;
  updatedAt?: number | null;
  git?: GitMetadata | null;
  pinned?: boolean;
  archived?: boolean;
  projectName?: string | null;
};

export type ConversationMetadata = {
  label: string;
  value: string;
};

export type ConversationBlock = {
  kind: "markdown" | "code" | "output" | "diff" | "json" | "attachment" | string;
  label?: string | null;
  content: string;
};

export type ConversationItem = {
  id?: string | null;
  kind: string;
  role: "user" | "assistant" | "activity" | "system" | string;
  title: string;
  status?: string | null;
  metadata: ConversationMetadata[];
  blocks: ConversationBlock[];
};

export type ConversationTurn = {
  id: string;
  status: string;
  startedAt?: number | null;
  completedAt?: number | null;
  durationMs?: number | null;
  error?: string | null;
  items: ConversationItem[];
};

export type SessionConversation = {
  sessionId: string;
  turns: ConversationTurn[];
  itemCount: number;
};

export type StartedTurn = {
  turnId: string;
  status: string;
};

export type CreatedSession = {
  sessionId: string;
  turnId: string;
  status: string;
};

export type InteractionOption = {
  label: string;
  description: string;
};

export type InteractionQuestion = {
  id: string;
  header: string;
  question: string;
  isSecret: boolean;
  options: InteractionOption[];
};

export type PendingInteraction = {
  requestId: string;
  threadId: string;
  turnId?: string | null;
  kind: "command_approval" | "file_approval" | "permission_approval" | "user_input" | "mcp_approval" | string;
  title: string;
  reason?: string | null;
  command?: string | null;
  cwd?: string | null;
  details: ConversationMetadata[];
  availableActions: string[];
  questions: InteractionQuestion[];
  startedAtMs?: number | null;
};

export type InteractionResolution = {
  action: string;
  answers?: Record<string, string[]>;
  formData?: unknown;
};

export type ResumeResult = {
  launched: boolean;
  terminal?: string | null;
  command: string;
  error?: string | null;
};

export type RuntimeStatus = {
  codexFound: boolean;
  codexVersion?: string | null;
  appServerAvailable: boolean;
  error?: string | null;
};
