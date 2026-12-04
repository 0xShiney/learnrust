/**
 * Two Shiki themes built from the lab palette instead of a stock theme.
 *
 * The rule for the landing page is "one rust accent, warm neutrals". A bundled
 * theme like `github-dark` brings five hues into a page that has one, so the
 * code window would read as a foreign object. Keywords take the accent because
 * they are the syntax that changes what the line does; strings and types get a
 * low-saturation tone that stays legible without competing.
 */
import type { ThemeRegistration } from 'shiki';

const tokenColors: ThemeRegistration['tokenColors'] = [
  {
    scope: ['comment', 'comment.line.double-slash.rust', 'punctuation.definition.comment'],
    settings: { foreground: '#8b8175', fontStyle: 'italic' },
  },
  {
    scope: [
      'keyword',
      'keyword.control',
      'keyword.other',
      'storage',
      'storage.type',
      'storage.modifier',
      'keyword.operator.rust',
      'punctuation.definition.keyword',
    ],
    settings: { foreground: '#b03d12' },
  },
  {
    scope: ['string', 'string.quoted', 'punctuation.definition.string', 'string.other'],
    settings: { foreground: '#6f7f63' },
  },
  {
    scope: ['constant.numeric', 'constant.language', 'constant.character'],
    settings: { foreground: '#8a6a3f' },
  },
  {
    scope: [
      'entity.name.type',
      'support.type',
      'entity.name.type.trait',
      'entity.name.type.enum',
      'entity.name.type.struct',
      'storage.type.primitive',
    ],
    settings: { foreground: '#5f6b78' },
  },
  {
    scope: ['entity.name.function', 'support.function', 'meta.function-call'],
    settings: { foreground: '#1a1714' },
  },
  {
    scope: ['variable', 'variable.other', 'meta.definition.variable'],
    settings: { foreground: '#1a1714' },
  },
  {
    scope: ['punctuation', 'meta.brace', 'keyword.operator'],
    settings: { foreground: '#8b8175' },
  },
];

export const labLight: ThemeRegistration = {
  name: 'lab-paper',
  type: 'light',
  colors: {
    'editor.background': '#f6f3ec',
    'editor.foreground': '#1a1714',
  },
  tokenColors,
};

export const labDark: ThemeRegistration = {
  name: 'lab-ink',
  type: 'dark',
  colors: {
    'editor.background': '#171513',
    'editor.foreground': '#f0ece5',
  },
  tokenColors: [
    {
      scope: ['comment', 'comment.line.double-slash.rust', 'punctuation.definition.comment'],
      settings: { foreground: '#8a8074', fontStyle: 'italic' },
    },
    {
      scope: [
        'keyword',
        'keyword.control',
        'keyword.other',
        'storage',
        'storage.type',
        'storage.modifier',
        'keyword.operator.rust',
        'punctuation.definition.keyword',
      ],
      settings: { foreground: '#ec7a45' },
    },
    {
      scope: ['string', 'string.quoted', 'punctuation.definition.string', 'string.other'],
      settings: { foreground: '#9db08a' },
    },
    {
      scope: ['constant.numeric', 'constant.language', 'constant.character'],
      settings: { foreground: '#c8a273' },
    },
    {
      scope: [
        'entity.name.type',
        'support.type',
        'entity.name.type.trait',
        'entity.name.type.enum',
        'entity.name.type.struct',
        'storage.type.primitive',
      ],
      settings: { foreground: '#9db0c2' },
    },
    {
      scope: ['entity.name.function', 'support.function', 'meta.function-call'],
      settings: { foreground: '#f0ece5' },
    },
    {
      scope: ['variable', 'variable.other', 'meta.definition.variable'],
      settings: { foreground: '#f0ece5' },
    },
    {
      scope: ['punctuation', 'meta.brace', 'keyword.operator'],
      settings: { foreground: '#8a8074' },
    },
  ],
};
