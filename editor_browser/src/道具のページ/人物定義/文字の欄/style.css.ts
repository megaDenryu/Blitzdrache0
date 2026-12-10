import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 下書きの状態の属性 = {
    attribute: 'data-draft',
    value: { 未送信: 'unsent', 食い違った: 'conflict' },
} as const

export const 下書き状態欄のクラス = style({
    display: 'none',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    fontSize: 見た目.文字.小さい,
})

globalStyle(`${下書き状態欄のクラス}[${下書きの状態の属性.attribute}]`, { display: 'flex' })

globalStyle(`${下書き状態欄のクラス}[${下書きの状態の属性.attribute}="${下書きの状態の属性.value.未送信}"]`, {
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})

globalStyle(`${下書き状態欄のクラス}[${下書きの状態の属性.attribute}="${下書きの状態の属性.value.食い違った}"]`, {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

export const 相手の今の値のクラス = style({ flexBasis: '100%', whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' })

globalStyle(`${相手の今の値のクラス}[hidden]`, { display: 'none' })

export const 一行の入力欄のクラス = style({ width: '100%', minWidth: 0 })

// 複数行の入力欄の高さは、入力欄と同じ文を、見えない状態で同じ格子の同じ場所へ重ね、格子の行の高さが文の量と幅に従って決まるようにして合わせる。
// 幅が変わっても、作ったときに入力欄が画面に付いていなくても、高さは文の折り返しに従う。重ねる文は、枠の属性 data-mirror に入れる。
export const 重ねる文の属性 = 'data-mirror'

const 入力欄の文字 = { padding: '8px', fontFamily: 'inherit', fontSize: '16px', lineHeight: 1.7 } as const

export const 自動で伸びる枠のクラス = style({
    display: 'grid',
    gridTemplateColumns: 'minmax(0, 1fr)',
    width: '100%',
    minWidth: 0,
    '::after': {
        ...入力欄の文字,
        content: `attr(${重ねる文の属性}) " "`,
        gridArea: '1 / 1',
        boxSizing: 'border-box',
        border: '1px solid transparent',
        visibility: 'hidden',
        pointerEvents: 'none',
        whiteSpace: 'pre-wrap',
        overflowWrap: 'break-word',
    },
})

export const 複数行の欄のクラス = style({
    ...入力欄の文字,
    gridArea: '1 / 1',
    width: '100%',
    minHeight: 見た目.寸法.押せる高さ,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
    color: 見た目.色.文字,
    resize: 'none',
    overflow: 'hidden',
    ':focus': { outline: 'none', borderColor: 見た目.色.強調 },
})

// 設定のように、複数の文を書く欄の枠の最低の高さ。
export const 高い枠のクラス = style({ minHeight: '6rem' })

export const 欄の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 見出し付きの欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', minWidth: 0 })
