import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 選択の状態 = {
    attribute: 'data-selected',
    value: { 選択中: 'true' },
} as const

export const 広い配置のクラス = style({ display: 'flex', gap: '16px', flex: '1 1 0', minHeight: 0 })

export const 狭い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', flex: '1 1 0', minHeight: 0 })

export const 一覧の枠のクラス = style({ display: 'flex', flexDirection: 'column', flex: '1 1 0', minWidth: 0, minHeight: 0, overflowY: 'auto' })

export const 操作の枠のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '0 0 260px', color: 見た目.色.弱い文字, lineHeight: 1.6 })

export const 数の一覧のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 数の項目のクラス = style({ textAlign: 'left', flex: '0 0 auto' })

globalStyle(`${数の項目のクラス}[${選択の状態.attribute}="${選択の状態.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    boxShadow: `inset 3px 0 0 ${見た目.色.強調}`,
})

export const 数の操作部品のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const ボタンの並びのクラス = style({ display: 'flex', gap: '8px', flexWrap: 'wrap' })
