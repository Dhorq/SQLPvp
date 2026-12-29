import { HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { tags as t } from '@lezer/highlight'
import { EditorView } from '@uiw/react-codemirror'

export const editorTheme = [
  EditorView.theme(
    {
      '&': { fontSize: '15px', height: '100%', backgroundColor: 'transparent', color: 'var(--foreground)' },
      '&.cm-focused': { outline: 'none' },
      '.cm-content': { padding: '16px 0', caretColor: 'var(--you)' },
      '.cm-tooltip, .cm-scroller': { fontFamily: 'JetBrains Mono Variable, monospace' },
      '.cm-scroller': { lineHeight: '1.65' },
      '.cm-cursor': { borderLeftColor: 'var(--you)', borderLeftWidth: '2px' },
      '.cm-gutters': { backgroundColor: 'transparent', color: '#85858b', border: 'none', paddingLeft: '8px' },
      '.cm-activeLine, .cm-activeLineGutter': { backgroundColor: 'rgb(237 237 237 / 0.04)' },
      '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground': {
        backgroundColor: 'rgb(237 237 237 / 0.18)',
      },
      '.cm-placeholder': { color: '#85858b' },
      '.cm-tooltip': {
        backgroundColor: 'var(--popover)',
        border: '1px solid var(--input)',
        borderRadius: '8px',
        overflow: 'hidden',
      },
      '.cm-tooltip-autocomplete ul li': { padding: '4px 8px' },
      '.cm-tooltip-autocomplete ul li[aria-selected]': { backgroundColor: 'var(--raised)', color: 'var(--foreground)' },
    },
    { dark: true },
  ),
  syntaxHighlighting(
    HighlightStyle.define([
      { tag: t.keyword, color: '#ededed', fontWeight: '500' },
      { tag: [t.string, t.special(t.string)], color: '#4cc38a' },
      { tag: [t.number, t.bool, t.null], color: '#f5c84b' },
      { tag: [t.name, t.operator, t.punctuation, t.typeName], color: '#b9b9be' },
      { tag: t.comment, color: '#85858b' },
    ]),
  ),
]
