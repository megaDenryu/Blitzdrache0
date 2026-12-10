import { style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const エクスプローラーのクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '16px',
    padding: 見た目.寸法.余白,
})

export const 小見出しのクラス = style({
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
    color: 見た目.色.弱い文字,
})

export const フォームのクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 場所のクラス = style({ fontSize: 見た目.文字.小さい, wordBreak: 'break-all' })

export const 操作欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 絞り込みの行のクラス = style({ display: 'flex', gap: '8px' })

export const 絞り込み入力のクラス = style({ flex: '1 1 0', minWidth: 0 })

export const 案内のクラス = style({ fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字, lineHeight: 1.6 })
