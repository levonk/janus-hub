/**
 * Codex event schemas
 * Based on Codex hook specifications
 */

import { EventMetadata, EventSource } from "./common";

/**
 * Codex event types
 */
export enum CodexEventType {
  SESSION_START = "session-start",
  SESSION_END = "session-end",
  PRE_ACTION = "pre-action",
  POST_ACTION = "post-action",
  PRE_FILE_READ = "pre-file-read",
  POST_FILE_READ = "post-file-read",
  PRE_FILE_WRITE = "pre-file-write",
  POST_FILE_WRITE = "post-file-write",
  PRE_COMMAND = "pre-command",
  POST_COMMAND = "post-command",
  ERROR = "error",
}

/**
 * Action information
 */
export interface CodexActionInfo {
  /** Action type */
  type: string;
  /** Action parameters */
  parameters?: Record<string, unknown>;
  /** Action target (file, URL, etc.) */
  target?: string;
}

/**
 * File information
 */
export interface CodexFileInfo {
  /** File path */
  path: string;
  /** File size in bytes */
  size?: number;
  /** File type */
  fileType?: string;
}

/**
 * Command information
 */
export interface CodexCommandInfo {
  /** Command string */
  command: string;
  /** Working directory */
  cwd?: string;
  /** Shell type */
  shell?: string;
}

/**
 * Session start event payload
 */
export interface CodexSessionStartPayload {
  /** Session ID */
  sessionId: string;
  /** User identifier */
  userId?: string;
  /** Workspace path */
  workspacePath?: string;
  /** Codex version */
  version?: string;
}

/**
 * Session end event payload
 */
export interface CodexSessionEndPayload {
  /** Session ID */
  sessionId: string;
  /** Session duration in milliseconds */
  duration: number;
  /** Total number of actions in session */
  actionCount: number;
  /** Exit reason */
  exitReason?: string;
}

/**
 * Pre-action event payload
 */
export interface CodexPreActionPayload {
  /** Action information */
  action: CodexActionInfo;
  /** Context information */
  context?: {
    file?: CodexFileInfo;
    prompt?: string;
  };
}

/**
 * Post-action event payload
 */
export interface CodexPostActionPayload {
  /** Action information */
  action: CodexActionInfo;
  /** Action execution result */
  result: {
    success: boolean;
    output?: string;
    error?: string;
    duration?: number;
  };
}

/**
 * Pre-file-read event payload
 */
export interface CodexPreFileReadPayload {
  /** File information */
  file: CodexFileInfo;
  /** Read reason */
  reason?: string;
}

/**
 * Post-file-read event payload
 */
export interface CodexPostFileReadPayload {
  /** File information */
  file: CodexFileInfo;
  /** Content preview (first N characters) */
  preview?: string;
  /** Read duration in milliseconds */
  duration?: number;
}

/**
 * Pre-file-write event payload
 */
export interface CodexPreFileWritePayload {
  /** File information */
  file: CodexFileInfo;
  /** Write operation type (create, update, delete) */
  operation: "create" | "update" | "delete";
  /** Content preview */
  preview?: string;
}

/**
 * Post-file-write event payload
 */
export interface CodexPostFileWritePayload {
  /** File information */
  file: CodexFileInfo;
  /** Write operation type */
  operation: "create" | "update" | "delete";
  /** Success status */
  success: boolean;
  /** Error message if failed */
  error?: string;
  /** Write duration in milliseconds */
  duration?: number;
}

/**
 * Pre-command event payload
 */
export interface CodexPreCommandPayload {
  /** Command information */
  command: CodexCommandInfo;
  /** Command reason */
  reason?: string;
}

/**
 * Post-command event payload
 */
export interface CodexPostCommandPayload {
  /** Command information */
  command: CodexCommandInfo;
  /** Exit code */
  exitCode: number;
  /** Output (stdout + stderr) */
  output?: string;
  /** Execution duration in milliseconds */
  duration?: number;
}

/**
 * Error event payload
 */
export interface CodexErrorPayload {
  /** Error type */
  errorType: string;
  /** Error message */
  message: string;
  /** Stack trace */
  stack?: string;
  /** Context information */
  context?: {
    action?: CodexActionInfo;
    file?: CodexFileInfo;
    command?: CodexCommandInfo;
  };
}

/**
 * Complete Codex event
 */
export interface CodexEvent {
  /** Event metadata */
  metadata: EventMetadata & {
    source: EventSource.CODEX;
  };
  /** Event type */
  eventType: CodexEventType;
  /** Event payload (typed based on eventType) */
  payload:
    | CodexSessionStartPayload
    | CodexSessionEndPayload
    | CodexPreActionPayload
    | CodexPostActionPayload
    | CodexPreFileReadPayload
    | CodexPostFileReadPayload
    | CodexPreFileWritePayload
    | CodexPostFileWritePayload
    | CodexPreCommandPayload
    | CodexPostCommandPayload
    | CodexErrorPayload;
}
