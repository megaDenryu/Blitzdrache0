import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const モーダルの印 = { attribute: 'data-modal-open', value: { 開いている: 'true' } } as const

export const モーダルの枠のクラス = style({
    display: 'none',
    position: 'fixed',
    inset: 0,
    zIndex: 1000,
    alignItems: 'center',
    justifyContent: 'center',
    padding: '16px',
    backgroundColor: 'rgba(0, 0, 0, 0.7)',
})

globalStyle(`${モーダルの枠のクラス}[${モーダルの印.attribute}="${モーダルの印.value.開いている}"]`, { display: 'flex' })

export const モーダルの中身のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    alignItems: 'center',
    maxWidth: '100%',
    maxHeight: '100%',
    padding: '12px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const モーダルのメディアのクラス = style({ display: 'flex', justifyContent: 'center', maxWidth: '100%', maxHeight: '80vh' })

export const モーダルの画像のクラス = style({ maxWidth: '100%', maxHeight: '80vh', objectFit: 'contain' })

export const モーダルの動画のクラス = style({ maxWidth: '100%', maxHeight: '80vh' })

export const モーダルの音声のクラス = style({ width: 'min(480px, 100%)' })
