// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/settings-mcp.ts
// The MCP section of Settings: the switches, the setup blocks, the token and the last calls.
//
// 2026-12-13 (maintainer's test on macOS 26). A switch shows its new value at once and is
// saved in the background, one change after another; the section is not drawn again, so the page does
// not jump and focus stays where it was. A failed save puts the switch back and says why.
// What the explanations say was read from the code: src-tauri/src/mcp/tools_def.rs (the tools),
// http.rs (127.0.0.1, port 47833, bearer token, localhost origins only), socket.rs and
// src/bin/echo-voice-mcp.rs (the program reads the token file itself).

import { el, clear, on } from './dom';
import { toggleRow, button, confirmAction, section } from './controls';
import { isLocked } from './lock';
import { mcpSnippets } from './mcp-snippets';
import { formatWhen } from './format';
import { tzOffsetMinutes } from './platform';
import { getMcp, setMcp, newMcpToken } from '../api/mcp';
import { copyText } from '../api/transcripts';
import type { Effective } from '../types/settings';
import type { McpInfo } from '../types/mcp';

/** The words of the confirmation shown before MCP is switched on (maintainer, 2026-12-13). */
export const MCP_CONFIRM_MESSAGE =
  'Understand that your words will be sent on the network via MCP, unless your MCP only connects to a local model.';

/** The one port the HTTP address listens on (MCP_PORT in src-tauri/src/mcp/http.rs). */
const HTTP_PORT = 47833;

/** The four switches as the page shows them. */
interface Switches {
  on: boolean;
  httpOn: boolean;
  dictionaryAdd: boolean;
  tidyEdit: boolean;
}

/** A short "What is this?" fold-out with the given paragraphs and, when given, a list. */
function explain(summary: string, paragraphs: string[], listKind?: 'ol' | 'ul', items?: string[]): HTMLElement {
  const box = el('details', { class: 'ev-folded ev-explain' }, el('summary', {}, summary));
  for (const text of paragraphs) box.append(el('p', { class: 'ev-help' }, text));
  if (listKind !== undefined && items !== undefined) {
    box.append(el(listKind, {}, ...items.map((item) => el('li', {}, item))));
  }
  return box;
}

/** The checkbox inside a toggle row. */
function boxOf(row: HTMLElement): HTMLInputElement {
  const box = row.querySelector('input');
  if (box === null) throw new Error('A toggle row has no checkbox.');
  return box;
}

/** Draws the MCP section: the switches at once, then the setup blocks and the last calls once the core answers. */
export function mcpSection(effective: Effective): HTMLElement {
  const settings = effective.settings;
  // What the page shows now, and what the core last confirmed.
  const shown: Switches = {
    on: settings.mcpOn,
    httpOn: settings.mcpHttpOn,
    dictionaryAdd: settings.mcpDictionaryAdd,
    tidyEdit: settings.mcpTidyEdit,
  };
  let confirmed: Switches = { ...shown };
  let chain: Promise<void> = Promise.resolve();

  const onRow = toggleRow('MCP on', shown.on, isLocked(effective, 'mcpOn'), (value) => onToggle(value));
  const httpRow = toggleRow('HTTP address', shown.httpOn, isLocked(effective, 'mcpHttpOn'), (value) => {
    change({ httpOn: value });
  });
  const addRow = toggleRow(
    'Let MCP add dictionary words',
    shown.dictionaryAdd,
    isLocked(effective, 'mcpDictionaryAdd'),
    (value) => change({ dictionaryAdd: value }),
  );
  const tidyRow = toggleRow(
    'Let MCP change tidy rules',
    shown.tidyEdit,
    isLocked(effective, 'mcpTidyEdit'),
    (value) => change({ tidyEdit: value }),
  );
  const tidyNote = el(
    'p',
    { class: 'ev-help' },
    'Connected apps can add, change, move and remove tidy rules. Starting rules can only be switched on or off.',
  );

  const httpFold = explain('What is this?', [
    `This is a web address on this computer only: http://127.0.0.1:${HTTP_PORT}/mcp. Other computers cannot reach it, `
    + 'and it answers only an app that sends the token below. You do not need it for the five apps above: they '
    + 'start the Echo Voice MCP program themselves.',
    'Switch it on only for an app that connects to an HTTP address instead of starting a program. Then copy the '
    + '"HTTP address" block that appears below into that app\'s settings for an HTTP MCP server.',
  ]);
  const problems = el('div');
  const setup = el('div');
  const tokenBox = el('div');
  const callsBox = el('div');
  const rest = el('div', {}, setup, tokenBox, callsBox);

  const root = section(
    'MCP',
    el('p', { class: 'ev-help' },
      'MCP lets an AI app on this computer (Claude Code, Claude Desktop, Codex, Mistral Vibe or VS Code) '
      + 'read your transcripts, use your dictionary and look at your tidy rules, through the Echo Voice MCP program. '
      + 'No MCP tool can start or stop the microphone.'),
    onRow,
    explain(
      'What is this?',
      [
        'Switched on, an AI app can ask Echo Voice for your latest and held transcripts, wait for your next one, '
        + 'read your dictionary words and read your tidy rules. It can add dictionary words, or add, change, move and remove tidy rules, only if you allow that below. '
        + 'Echo Voice must be running, with MCP on, for the app to get an answer.',
        'To connect an app:',
      ],
      'ol',
      [
        'Copy the block for your app below.',
        "Paste it into that app's MCP settings or config file. Each block says where it goes: Claude Code takes a "
        + "command in a terminal; Claude Desktop, Codex, Mistral Vibe and VS Code each have a config file.",
        'Restart that app.',
        'Ask it something like "list my recent Echo Voice transcripts".',
      ],
    ),
    httpRow,
    httpFold,
    addRow,
    tidyRow,
    tidyNote,
    problems,
    rest,
  );
  // The HTTP and dictionary rows, and everything below, belong to a switched-on MCP.
  const lowerRows = [httpRow, httpFold, addRow, tidyRow, tidyNote];

  /** Shows or hides what only matters when MCP is on. Runs at once on a switch, with no waiting for the core. */
  const showState = (): void => {
    for (const node of [...lowerRows, rest]) node.hidden = !shown.on;
  };

  const showProblem = (message: string): void => {
    clear(problems);
    const line = el('p', { class: 'ev-notice ev-notice-problem', role: 'alert' }, message);
    on(line, 'click', () => line.remove());
    problems.append(line);
  };

  /** Puts the switches on the page back to what the core last confirmed. */
  const rollBack = (): void => {
    Object.assign(shown, confirmed);
    boxOf(onRow).checked = shown.on;
    boxOf(httpRow).checked = shown.httpOn;
    boxOf(addRow).checked = shown.dictionaryAdd;
    boxOf(tidyRow).checked = shown.tidyEdit;
    showState();
  };

  /** Saves the switches as they stand, after any save already on its way. */
  const send = (): void => {
    const want: Switches = { ...shown };
    chain = chain.then(async () => {
      try {
        const next = await setMcp(want.on, want.httpOn, want.dictionaryAdd, want.tidyEdit);
        confirmed = {
          on: next.on,
          httpOn: next.httpOn,
          dictionaryAdd: next.dictionaryAdd,
          tidyEdit: next.tidyEdit,
        };
        drawDetails(next);
      } catch (message: unknown) {
        showProblem(typeof message === 'string' ? message : 'MCP could not be changed. Try again.');
        rollBack();
      }
    });
  };

  const change = (patch: Partial<Switches>): void => {
    clear(problems);
    Object.assign(shown, patch);
    showState();
    send();
  };

  function onToggle(value: boolean): void {
    if (!value) {
      change({ on: false });
      return;
    }
    // Switching MCP on can send words over the network, so the person is asked first. Cancel leaves it off.
    boxOf(onRow).checked = false;
    void confirmAction(MCP_CONFIRM_MESSAGE, 'Switch on').then((yes) => {
      if (!yes) return;
      boxOf(onRow).checked = true;
      change({ on: true });
    });
  }

  /** Draws the setup blocks, the token button and the last calls from what the core reported. */
  function drawDetails(data: McpInfo): void {
    clear(setup);
    for (const snippet of mcpSnippets(data)) {
      const card = el('div', { class: 'ev-card' });
      card.appendChild(el('h3', {}, snippet.title));
      card.appendChild(el('p', { class: 'ev-help' }, snippet.where));
      card.appendChild(el('pre', { class: 'ev-code' }, snippet.text));
      card.appendChild(
        button('Copy', () => {
          void copyText(snippet.text).catch((message: string) => showProblem(message));
        }),
      );
      setup.appendChild(card);
    }

    clear(tokenBox);
    tokenBox.appendChild(
      el('div', { class: 'ev-mcp-actions' },
        button('Make a new token', () => {
          void confirmAction(
            'This replaces the token. Clients using the old one will need the new one.',
            'Make a new token',
          ).then((yes) => {
            if (!yes) return;
            chain = chain.then(async () => {
              try {
                const next = await newMcpToken();
                drawDetails(next);
              } catch (message: unknown) {
                showProblem(typeof message === 'string' ? message : 'The token could not be changed. Try again.');
              }
            });
          });
        }),
      ),
    );
    tokenBox.appendChild(
      explain('What is this?', [
        'The token is the password for the HTTP address. It is an MCP access token, not an API key, and it costs nothing.',
        'Only the HTTP address needs it. Apps that start the Echo Voice MCP program read the token themselves, '
        + 'also after a new one is made, so they need nothing from you.',
        'An app that uses the HTTP address sends the token in its "Authorization" header, as the word Bearer, '
        + 'a space, then the token (the "HTTP address" block shows this). Making a new token stops the old one '
        + 'working: an app that still has the old token is refused until you give it the new one.',
      ]),
    );

    clear(callsBox);
    const calls = el('div', { class: 'ev-card' });
    calls.appendChild(el('h3', {}, 'Last calls'));
    if (data.calls.length === 0) {
      calls.appendChild(el('p', { class: 'ev-help' }, 'No MCP calls yet.'));
    } else {
      const offset = tzOffsetMinutes();
      const now = Date.now();
      for (const call of data.calls) {
        // CHOICE: the UTC time is turned into milliseconds to use the shared local-time formatter.
        const when = formatWhen(Date.parse(call.utc), now, offset);
        calls.appendChild(el('p', {}, `${when} ${call.client} ${call.tool}`));
      }
    }
    callsBox.appendChild(calls);
  }

  showState();
  void getMcp()
    .then((data) => {
      drawDetails(data);
    })
    .catch((message: unknown) => showProblem(typeof message === 'string' ? message : 'MCP could not be read. Try again.'));

  return root;
}
