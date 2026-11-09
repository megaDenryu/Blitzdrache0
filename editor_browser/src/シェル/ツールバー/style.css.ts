import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 未保存の状態 = {
    attribute: 'data-unsaved',
    value: { 未保存: 'true' },
} as const

export const ツールバーのクラス = style({ display: 'flex', gap: '4px', flex: '0 0 auto' })

export const 保存のボタンのクラス = style({})

globalStyle(`${保存のボタンのクラス}[${未保存の状態.attribute}="${未保存の状態.value.未保存}"]`, {
    backgroundColor: 見た目.色.強調,
    borderColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
})
