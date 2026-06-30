/**
 * Claude Code event schemas
 * Based on Claude Code hook specifications
 */

import { EventMetadata, EventSource } from "./common";

/**
 * Claude Code event types
 */
export enum ClaudeEventType {
  SESSION_START = "session-start",
  SESSION_END = "session-end",
  PRE_TOOL_USE = "pre-tool-use",
  POST_TOOL_USE = "post-tool-use",
  PRE_READ_CODE = "pre-read-code",
  POST_READ_CODE = "post-read-code",
  PRE_WRITE_CODE = "pre-write-code",
  POST_WRITE_CODE = "post-write-code",
  PRE_RUN_COMMAND = "pre-run-command",
  POST_RUN_COMMAND = "post-run-command",
  PRE_USER_PROMPT = "pre-user-prompt",
  POST_MODEL_RESPONSE = "post-model-response",
  NOTIFICATION = "notification",
  PERMISSION_REQUEST = "permission-request",
  STOP = "stop",
  SUBAGENT_START = "subagent-start",
  SUBAGENT_STOP = "subagent-stop",
}

/**
 * Tool information
 */
export interface ClaudeToolInfo {
  /** Tool name */
  name: string;
  /** Tool type */
  type: string;
  /** Tool arguments */
  arguments?: Record<string, unknown>;
}

/**
 * Code file information
 */
export interface ClaudeCodeInfo {
  /** File path */
  path: string;
  /** Line numbers (if applicable) */
  lineStart?: number;
  lineEnd?: number;
  /** File size in bytes */
  size?: number;
}

/**
 * Command information
 */
export interface ClaudeCommandInfo {
  /** Command string */
  command: string;
  /** Working directory */
  cwd?: string;
  /** Environment variables */
  env?: Record<string, string>;
}

/**
 * Session start event payload
 */
export interface ClaudeSessionStartPayload {
  /** Session ID */
  sessionId: string;
  /** User identifier */
  userId?: string;
  /** Workspace path */
  workspacePath?: string;
  /** Claude Code version */
  version?: string;
}

/**
 * Session end event payload
 */
export interface ClaudeSessionEndPayload {
  /** Session ID */
  sessionId: string;
  /** Session duration in milliseconds */
  duration: number;
  /** Total number of events in session */
  eventCount: number;
  /** Exit reason */
  exitReason?: string;
}

/**
 * Pre-tool-use event payload
 */
export interface ClaudePreToolUsePayload {
  /** Tool information */
  tool: ClaudeToolInfo;
  /** Context information */
  context?: {
    file?: ClaudeCodeInfo;
    prompt?: string;
  };
}

/**
 * Post-tool-use event payload
 */
export interface ClaudePostToolUsePayload {
  /** Tool information */
  tool: ClaudeToolInfo;
  /** Tool execution result */
  result: {
    success: boolean;
    output?: string;
    error?: string;
    duration?: number;
  };
}

/**
 * Pre-read-code event payload
 */
export interface ClaudePreReadCodePayload {
  /** Code file information */
  code: ClaudeCodeInfo;
  /** Read reason */
  reason?: string;
}

/**
 * Post-read-code event payload
 */
export interface ClaudePostReadCodePayload {
  /** Code file information */
  code: ClaudeCodeInfo;
  /** Content preview (first N characters) */
  preview?: string;
  /** Read duration in milliseconds */
  duration?: number;
}

/**
 * Pre-write-code event payload
 */
export interface ClaudePreWriteCodePayload {
  /** Code file information */
  code: ClaudeCodeInfo;
  /** Write operation type (create, update, delete) */
  operation: "create" | "update" | "delete";
  /** Content preview */
  preview?: string;
}

/**
 * Post-write-code event payload
 */
export interface ClaudePostWriteCodePayload {
  /** Code file information */
  code: ClaudeCodeInfo;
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
 * Pre-run-command event payload
 */
export interface ClaudePreRunCommandPayload {
  /** Command information */
  command: ClaudeCommandInfo;
  /** Command reason */
  reason?: string;
}

/**
 * Post-run-command event payload
 */
export interface ClaudePostRunCommandPayload {
  /** Command information */
  command: ClaudeCommandInfo;
  /** Exit code */
  exitCode: number;
  /** Output (stdout + stderr) */
  output?: string;
  /** Execution duration in milliseconds */
  duration?: number;
}

/**
 * Pre-user-prompt event payload
 */
export interface ClaudePreUserPromptPayload {
  /** User prompt content */
  prompt: string;
  /** Prompt length in characters */
  length: number;
}

/**
 * Post-model-response event payload
 */
export interface ClaudePostModelResponsePayload {
  /** Model response content */
  response: string;
  /** Response length in characters */
  length: number;
  /** Model used */
  model?: string;
  /** Token usage */
  tokens?: {
    input: number;
    output: number;
  };
}

/**
 * Notification event payload
 */
export interface ClaudeNotificationPayload {
  /** Notification type */
  type: string;
  /** Notification message */
  message: string;
  /** Notification level (info, warning, error) */
  level: "info" | "warning" | "error";
}

/**
 * Permission request event payload
 */
export interface ClaudePermissionRequestPayload {
  /** Permission type */
  type: string;
  /** Permission description */
  description: string;
  /** Resource being accessed */
  resource?: string;
}

/**
 * Stop event payload
 */
export interface ClaudeStopPayload {
  /** Stop reason */
  reason: string;
  /** Session ID */
  sessionId?: string;
}

/**
 * Subagent start event payload
 */
export interface ClaudeSubagentStartPayload {
  /** Subagent ID */
  subagentId: string;
  /** Subagent type */
  type: string;
  /** Parent session ID */
  parentSessionId: string;
}

/**
 * Subagent stop event payload
 */
export interface ClaudeSubagentStopPayload {
  /** Subagent ID */
  subagentId: string;
  /** Subagent type */
  type: string;
  /** Parent session ID */
  parentSessionId: string;
  /** Duration in milliseconds */
  duration?: number;
  /** Exit reason */
  exitReason?: string;
}

/**
 * Complete Claude Code event
 */
export interface ClaudeEvent {
  /** Event metadata */
  metadata: EventMetadata & {
    source: EventSource.CLAUDE_CODE;
  };
  /** Event type */
  eventType: ClaudeEventType;
  /** Event payload (typed based on eventType) */
  payload:
    | ClaudeSessionStartPayload
    | ClaudeSessionEndPayload
    | ClaudePreToolUsePayload
    | ClaudePostToolUsePayload
    | ClaudePreReadCodePayload
    | ClaudePostReadCodePayload
    | ClaudePreWriteCodePayload
    | ClaudePostWriteCodePayload
    | ClaudePreRunCommandPayload
    | ClaudePostRunCommandPayload
    | ClaudePreUserPromptPayload
    | ClaudePostModelResponsePayload
    | ClaudeNotificationPayload
    | ClaudePermissionRequestPayload
    | ClaudeStopPayload
    | ClaudeSubagentStartPayload
    | ClaudeSubagentStopPayload;
}
