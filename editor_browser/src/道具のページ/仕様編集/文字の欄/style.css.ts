import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 下書きの印 = {
    attribute: 'data-draft',
    value: { 未送信: 'unsent', 食い違った: 'conflict' },
} as const

export const 文字の欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', minWidth: 0 })

const 入力の見た目 = {
    width: '100%',
    minWidth: '6em',
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
} as const

export const 文字の入力欄のクラス = style(入力の見た目)

export const 選択の入力欄のクラス = style(入力の見た目)

export const 下書きの状態の帯のクラス = style({
    display: 'none',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    fontSize: 見た目.文字.小さい,
})

globalStyle(`${下書きの状態の帯のクラス}[${下書きの印.attribute}]`, { display: 'flex' })

globalStyle(`${下書きの状態の帯のクラス}[${下書きの印.attribute}="${下書きの印.value.未送信}"]`, {
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})

globalStyle(`${下書きの状態の帯のクラス}[${下書きの印.attribute}="${下書きの印.value.食い違った}"]`, {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

export const 相手の今の値のクラス = style({ flexBasis: '100%', whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' })

globalStyle(`${相手の今の値のクラス}[hidden]`, { display: 'none' })
