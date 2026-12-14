// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/types/policy.ts
// The organisation policy's shared types: the switches a policy file may set, the policy itself, and the report of what was read.
/** A policy switch: 'off' turns the feature off, 'allowed' lets the person use it. */
export type Allow = 'off' | 'allowed';
/** Keys as written in a policy file. */
export interface Policy {
  mcp: Allow | null;
  mcp_http: Allow | null;
  mcp_dictionary_add: Allow | null;
  mcp_tidy_edit: Allow | null;
  max_retention: number | null;
  default_retention: number | null;
  auto_paste: Allow | null;
  learn_from_other_apps: Allow | null;
  learning: Allow | null;
  model_download: Allow | null;
  models_allowed: string[] | null;
  cleanup_model: Allow | null;
  model_folder: string | null;
  dictionary_file: string | null;
}
/** One key in force, its value as text and where it came from. */
export interface PolicyEntry { key: string; value: string; source: string }
/** The policy in force, the entries behind it, and the problems found while reading it. */
export interface PolicyReport { policy: Policy; entries: PolicyEntry[]; problems: string[] }
