// SPDX-License-Identifier: GPL-3.0-only
// Copyright 2026 Ridgelines Research
// src/ui/dom.ts
// Small helpers for building and reading the page with plain DOM calls.

/**
 * Makes an element with attributes and children. Attributes are set with setAttribute.
 * Strings become text nodes, so they are never read as HTML.
 */
export function el<K extends keyof HTMLElementTagNameMap>(
  tag: K,
  attrs?: Record<string, string>,
  ...children: (Node | string)[]
): HTMLElementTagNameMap[K] {
  const node = document.createElement(tag);
  if (attrs) {
    for (const [name, value] of Object.entries(attrs)) {
      node.setAttribute(name, value);
    }
  }
  node.append(...children);
  return node;
}

/**
 * Removes every child of a node.
 */
export function clear(node: Element): void {
  while (node.firstChild) {
    node.removeChild(node.firstChild);
  }
}

/**
 * Finds an element by its id. Throws an error that names the id when it is missing.
 */
export function byId<T extends HTMLElement>(id: string): T {
  // CHOICE: the error is an English sentence for the developer; it is not shown to the person.
  const node = document.getElementById(id);
  if (!node) {
    throw new Error(`No element with the id "${id}" on this page.`);
  }
  return node as T;
}

/**
 * Adds an event listener to an element, the window or the document, with the event type checked.
 */
export function on<K extends keyof HTMLElementEventMap>(
  node: HTMLElement | Window | Document,
  type: K,
  handler: (e: HTMLElementEventMap[K]) => void
): void {
  const listener = (e: Event): void => {
    handler(e as HTMLElementEventMap[K]);
  };
  (node as EventTarget).addEventListener(type, listener);
}
