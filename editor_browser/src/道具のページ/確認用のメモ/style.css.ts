import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 未送信の状態 = {
    attribute: 'data-unsent',
    value: { 未送信: 'true' },
} as const

export const 広い配置のクラス = style({ display: 'flex', gap: '16px', flex: '1 1 0', minHeight: 0 })

export const 説明のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    flex: '0 0 220px',
    color: 見た目.色.弱い文字,
    lineHeight: 1.6,
})

export const 編集のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '1 1 0', minWidth: 0 })

export const 狭い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '1 1 0', minHeight: 0 })

export const メモの入力欄のクラス = style({
    flex: '1 1 0',
    minHeight: '160px',
    padding: 見た目.寸法.余白,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
    lineHeight: 1.6,
    resize: 'none',
})

export const メモの状態表示のクラス = style({ fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字 })

globalStyle(`${メモの状態表示のクラス}[${未送信の状態.attribute}="${未送信の状態.value.未送信}"]`, {
    color: 見た目.色.注意の文字,
    fontWeight: 'bold',
})
