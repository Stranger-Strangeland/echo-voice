// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-about.ts
// Shows the app version, network use, organisation policy and licences.
import { clear, el } from './dom';
import { section } from './controls';
import { formatWhen } from './format';
import { tzOffsetMinutes } from './platform';
import { getAbout } from '../api/settings';

/** Builds the About section and fills it with details from the core. */
export function aboutSection(): HTMLElement {
  const body = el('div', {}, el('p', { class: 'ev-help' }, 'Loading about details...'));
  const root = section('About', body);

  void getAbout().then((about) => {
    clear(body);
    body.append(
      el('div', { class: 'ev-card' },
        el('h3', {}, 'Echo Voice'),
        // 2026-12-14: the tagline.
        el('p', { class: 'ev-tagline' }, 'Keep your voice data nice and close.'),
        el('p', {}, `Version ${about.version}`),
        el('p', { class: 'ev-help' }, 'by Ridgelines Research'),
      ),
    );

    const network = el('div', { class: 'ev-card' }, el('h3', {}, 'Network use'));
    if (about.network.length === 0) {
      network.append(el('p', {}, 'Network use: none since installed'));
    } else {
      for (const use of about.network) {
        const parsed = Date.parse(use.utc);
        // CHOICE: Keep an unrecognised core timestamp visible rather than dropping the entry.
        const when = Number.isNaN(parsed)
          ? use.utc
          : formatWhen(parsed, Date.now(), tzOffsetMinutes());
        network.append(el('p', { class: 'ev-row' }, `${when}, ${use.host}, ${use.modelId}`));
      }
    }
    body.append(network);

    const policy = el('div', { class: 'ev-card' }, el('h3', {}, 'Organisation policy'));
    if (about.policy.entries.length === 0) {
      policy.append(el('p', {}, 'No organisation policy is set.'));
    }
    // 2026-12-13 (maintainer): say what a policy is and how one is set; nothing here sets it.
    policy.append(
      el('p', { class: 'ev-help' },
        'A policy is for organisations: IT uses it to fix or limit settings for everyone, for example '
        + 'turning off model downloads, the tidy rules, MCP or learning, choosing which models may be '
        + 'used, or keeping transcripts for at most a set time. A setting the policy fixes shows a padlock. '
        + 'On your own computer you do not need one, and it cannot be set from this window, on purpose: '
        + 'it is set by an administrator.'),
      el('p', { class: 'ev-help' },
        'Where Echo Voice reads it: on a Mac, a configuration profile for au.ridgelines.echo-voice '
        + '(managed preferences) or the file /Library/Application Support/Echo Voice/policy.json; on '
        + 'Windows, the registry key HKEY_LOCAL_MACHINE\\Software\\Policies\\Ridgelines Research\\Echo Voice '
        + 'or %ProgramData%\\Echo Voice\\policy.json; on Linux, /etc/echo-voice/policy.json. Changes are read '
        + 'within about 5 minutes.'),
    );
    if (about.policy.entries.length === 0) {
      // Nothing more to list.
    } else {
      for (const entry of about.policy.entries) {
        policy.append(
          el('div', { class: 'ev-row' },
            el('span', { class: 'ev-label' }, entry.key),
            el('span', {}, entry.value),
            el('span', { class: 'ev-help' }, entry.source),
          ),
        );
      }
    }
    for (const problem of about.policy.problems) {
      policy.append(el('p', { class: 'ev-notice-problem' }, problem));
    }
    body.append(policy);

    const licences = el('div', { class: 'ev-card' }, el('h3', {}, 'Licences'));
    for (const licence of about.licences) {
      licences.append(
        el('p', { class: 'ev-row' }, `${licence.name}: ${licence.licence}`),
      );
    }
    body.append(licences);
  }).catch((error: unknown) => {
    clear(body);
    // CHOICE: Give a plain fallback when the core rejects with a non-string value.
    const message = typeof error === 'string'
      ? error
      : 'About details could not be loaded. Close Settings and try again.';
    body.append(el('p', { class: 'ev-notice-problem' }, message));
  });

  return root;
}
