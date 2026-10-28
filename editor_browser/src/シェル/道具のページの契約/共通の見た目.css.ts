import { assignVars, createGlobalTheme, globalStyle, style } from '@vanilla-extract/css'

// 見た目とは、シェルと道具のページが共有する配色・寸法・文字の大きさの CSS 変数のことである。
// 道具のページはシェルを知らないため、共有は契約の中のこの変数で行う。暗いテーマは、利用者の端末の設定に従う。
export const 見た目 = createGlobalTheme(':root', {
    色: {
        背景: '#f4f5f7',
        面: '#ffffff',
        文字: '#1c2230',
        弱い文字: '#596275',
        線: '#cdd3dd',
        強調: '#2457c5',
        強調の文字: '#ffffff',
        注意の面: '#fff3cd',
        注意の文字: '#5a4300',
        危険の面: '#fde2e2',
        危険の文字: '#7a1010',
    },
    寸法: { 押せる高さ: '44px', 余白: '12px', 角丸: '6px' },
    文字: { 本文: '15px', 小さい: '13px' },
})

globalStyle(':root', {
    colorScheme: 'light dark',
    '@media': {
        '(prefers-color-scheme: dark)': {
            vars: assignVars(見た目.色, {
                背景: '#14171f',
                面: '#1d222d',
                文字: '#e6e9f0',
                弱い文字: '#a3adc0',
                線: '#38404f',
                強調: '#6a9bff',
                強調の文字: '#0c1220',
                注意の面: '#4a3b0c',
                注意の文字: '#ffe39a',
                危険の面: '#5a1f1f',
                危険の文字: '#ffc9c9',
            }),
        },
    },
})

globalStyle('html, body', {
    margin: 0,
    height: '100%',
    backgroundColor: 見た目.色.背景,
    color: 見た目.色.文字,
    fontFamily: '"Hiragino Sans", "Yu Gothic UI", "Meiryo", system-ui, sans-serif',
    fontSize: 見た目.文字.本文,
})

globalStyle('*', { boxSizing: 'border-box' })

export const ボタンのクラス = style({
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: 見た目.文字.本文,
    cursor: 'pointer',
    ':active': { backgroundColor: 見た目.色.背景 },
    ':disabled': { opacity: 0.45, cursor: 'default' },
})

// 入力欄の文字の大きさを 16px にするのは、スマホのブラウザが小さい文字の入力欄へ寄せて拡大するのを防ぐためである。
export const 入力欄のクラス = style({
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
})
