import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 表示の選択の属性 = { attribute: 'data-view-active', value: { 選択中: 'true' } } as const

export const 表示の切り替えのクラス = style({ display: 'flex', gap: '8px', alignItems: 'center' })

export const 表示のボタンのクラス = style({ minWidth: '88px' })

globalStyle(`${表示のボタンのクラス}[${表示の選択の属性.attribute}="${表示の選択の属性.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    backgroundColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
    fontWeight: 'bold',
})
