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

export const 道具の節のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 保存先のボタンのクラス = style({ textAlign: 'left', wordBreak: 'break-all' })

export const 案内のクラス = style({ fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字, lineHeight: 1.6 })

export const 領域のクラス = style({ display: 'flex', flexDirection: 'column', gap: '16px' })
