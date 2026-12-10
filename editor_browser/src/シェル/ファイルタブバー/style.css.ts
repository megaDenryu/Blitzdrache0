import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 向きの状態 = {
    attribute: 'data-direction',
    value: { 横: 'horizontal', 縦: 'vertical' },
} as const

export const 選択の状態 = {
    attribute: 'data-selected',
    value: { 選択中: 'true' },
} as const

export const ファイルタブバーのクラス = style({
    display: 'flex',
    gap: '4px',
    minWidth: 0,
    overflowX: 'auto',
})

// 縦に並べるのは引き出しの中であり、そこでは開いているファイルが増えるので、高さを引き出しの4割までにして、その中でスクロールする。
globalStyle(`${ファイルタブバーのクラス}[${向きの状態.attribute}="${向きの状態.value.縦}"]`, {
    flexDirection: 'column',
    flex: '0 0 auto',
    maxHeight: '40%',
    overflowX: 'hidden',
    overflowY: 'auto',
})

export const タブの見出しのクラス = style({
    display: 'flex',
    alignItems: 'stretch',
    flex: '0 0 auto',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

globalStyle(`${タブの見出しのクラス}[${選択の状態.attribute}="${選択の状態.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    boxShadow: `inset 0 -3px 0 ${見た目.色.強調}`,
})

const 見出しの中のボタン = {
    minHeight: 見た目.寸法.押せる高さ,
    border: 'none',
    background: 'transparent',
    color: 見た目.色.文字,
    fontSize: 見た目.文字.本文,
    cursor: 'pointer',
} as const

export const タブの名前のクラス = style({ ...見出しの中のボタン, padding: `0 ${見た目.寸法.余白}`, textAlign: 'left', flex: '1 1 auto' })

export const タブの閉じるのクラス = style({ ...見出しの中のボタン, minWidth: 見た目.寸法.押せる高さ, color: 見た目.色.弱い文字 })
