// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Shows a program that a page has in several languages, one block after another, in one language:
// the one the reader picked last, on any page.

const LANGUAGE_NAMES = {
  python: 'Python',
  js: 'JavaScript',
  java: 'Java',
  csharp: 'C#',
  cpp: 'C++',
  go: 'Go',
  rust: 'Rust',
  swift: 'Swift',
  dart: 'Dart',
  ruby: 'Ruby',
  r: 'R',
};
const STORAGE_KEY = 'alqontrol-language';

const programs = findPrograms();
for (const blocks of programs) {
  addPicker(blocks);
}
pickLanguage(readPickedLanguage());

/** Each program of the page, as a map from its languages to its blocks of code. */
function findPrograms() {
  const programs = [];
  let previous = null;
  for (const block of document.querySelectorAll('main pre')) {
    const language = getLanguage(block);
    if (!language) {
      continue;
    }
    const isSameProgram =
      previous !== null && block.previousElementSibling === previous && !programs.at(-1).has(language);
    if (!isSameProgram) {
      programs.push(new Map());
    }
    programs.at(-1).set(language, block);
    previous = block;
  }
  return programs.filter((blocks) => blocks.size > 1);
}

/** The language of a block of code, or undefined if it is none of those above. */
function getLanguage(block) {
  const classes = [...(block.querySelector('code')?.classList ?? [])];
  return Object.keys(LANGUAGE_NAMES).find((language) => classes.includes(`language-${language}`));
}

/** Puts a button for each language of a program above it. */
function addPicker(blocks) {
  const picker = document.createElement('div');
  picker.className = 'language-picker';
  picker.setAttribute('role', 'group');
  picker.setAttribute('aria-label', 'Language');
  for (const language of blocks.keys()) {
    const button = document.createElement('button');
    button.type = 'button';
    button.textContent = LANGUAGE_NAMES[language];
    button.dataset.language = language;
    button.addEventListener('click', () => {
      const top = picker.getBoundingClientRect().top;
      savePickedLanguage(language);
      pickLanguage(language);
      // The programs above may have become longer or shorter: the reader stays at this one.
      window.scrollBy(0, picker.getBoundingClientRect().top - top);
    });
    picker.append(button);
  }
  const [firstBlock] = blocks.values();
  firstBlock.before(picker);
  blocks.picker = picker;
}

/** Shows every program in a language, or in its first one if it does not have it. */
function pickLanguage(language) {
  for (const blocks of programs) {
    const shown = blocks.has(language) ? language : [...blocks.keys()][0];
    for (const [each, block] of blocks) {
      block.hidden = each !== shown;
    }
    for (const button of blocks.picker.children) {
      button.setAttribute('aria-pressed', String(button.dataset.language === shown));
    }
  }
}

/** The language picked last. A browser may keep nothing, and then there is none. */
function readPickedLanguage() {
  try {
    return localStorage.getItem(STORAGE_KEY);
  } catch {
    return null;
  }
}

function savePickedLanguage(language) {
  try {
    localStorage.setItem(STORAGE_KEY, language);
  } catch {
    // The language is picked for this page alone.
  }
}
