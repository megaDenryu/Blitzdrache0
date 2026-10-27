import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 下書きの状態の属性 = {
    attribute: 'data-draft',
    value: { 未送信: 'unsent', 食い違った: 'conflict' },
} as const

export const 下書きの状態の帯のクラス = style({
    display: 'none',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    fontSize: 見た目.文字.小さい,
})

globalStyle(`${下書きの状態の帯のクラス}[${下書きの状態の属性.attribute}]`, { display: 'flex' })

globalStyle(`${下書きの状態の帯のクラス}[${下書きの状態の属性.attribute}="${下書きの状態の属性.value.未送信}"]`, {
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})

globalStyle(`${下書きの状態の帯のクラス}[${下書きの状態の属性.attribute}="${下書きの状態の属性.value.食い違った}"]`, {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})
