import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../道具のページの契約/共通の見た目.css.ts'

export const 深さの変数 = '--行の深さ'

export const 開閉の状態 = {
    attribute: 'data-open',
    value: { 開いている: 'true' },
} as const

export const 選択の状態 = {
    attribute: 'data-selected',
    value: { 選択中: 'true' },
} as const

// 木の領域は、エクスプローラーの縦の残りを埋め、その中だけをスクロールさせる。件数が増えうるのは木だけであり、場所とフォームは固定して画面に残す。
// 高さの下限は、操作欄とフォームだけで縦が埋まる低い画面でも、木の行が数行は見えるようにするためである。
export const 領域のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '2px',
    flex: '1 1 0',
    minHeight: '8em',
    overflowY: 'auto',
})

export const 行の入れ物のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '2px',
    flex: '0 0 auto',
})

export const 行の外枠のクラス = style({ display: 'flex', flexDirection: 'column' })

// 選んでいる行は、色だけに頼らず、枠でも示す。枠は内側に描き、行の大きさを変えない。
export const 行のボタンのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '2px 8px',
    width: '100%',
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    paddingLeft: `calc(${見た目.寸法.余白} + var(${深さの変数}, 0) * 16px)`,
    border: 'none',
    borderRadius: 見た目.寸法.角丸,
    background: 'transparent',
    color: 見た目.色.文字,
    fontSize: 見た目.文字.本文,
    textAlign: 'left',
    wordBreak: 'break-all',
    cursor: 'pointer',
    ':active': { backgroundColor: 見た目.色.背景 },
})

globalStyle(`${行のボタンのクラス}[${選択の状態.attribute}="${選択の状態.value.選択中}"]`, {
    outline: `2px solid ${見た目.色.強調}`,
    outlineOffset: '-2px',
    fontWeight: 'bold',
})

export const 開閉の印のクラス = style({
    flex: '0 0 auto',
    width: '6px',
    height: '6px',
    borderRight: `2px solid ${見た目.色.弱い文字}`,
    borderBottom: `2px solid ${見た目.色.弱い文字}`,
    transform: 'rotate(-45deg)',
    marginRight: '4px',
})

globalStyle(`${行のボタンのクラス}[${開閉の状態.attribute}="${開閉の状態.value.開いている}"] > ${開閉の印のクラス}`, {
    transform: 'rotate(45deg)',
})

export const 名前のクラス = style({ flex: '1 1 auto' })

export const 種類の見出しのクラス = style({
    flex: '0 0 auto',
    padding: '0 6px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    fontSize: 見た目.文字.小さい,
    color: 見た目.色.弱い文字,
})

export const 自動保存の文のクラス = style({
    flex: '0 0 auto',
    padding: '0 6px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    fontSize: 見た目.文字.小さい,
})

export const 理由のクラス = style({
    padding: `0 ${見た目.寸法.余白} 4px`,
    paddingLeft: `calc(${見た目.寸法.余白} + var(${深さの変数}, 0) * 16px)`,
    fontSize: 見た目.文字.小さい,
    color: 見た目.色.弱い文字,
    lineHeight: 1.6,
})
