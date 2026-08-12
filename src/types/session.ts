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
