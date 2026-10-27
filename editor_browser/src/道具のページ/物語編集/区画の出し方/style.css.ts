import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 開いている属性 = { attribute: 'data-open', value: { 開いている: 'true' } } as const

export const 覆いのクラス = style({
    display: 'none',
    position: 'fixed',
    inset: 0,
    zIndex: 1000,
    alignItems: 'center',
    justifyContent: 'center',
    padding: '16px',
    backgroundColor: 'rgba(0, 0, 0, 0.55)',
})

globalStyle(`${覆いのクラス}[${開いている属性.attribute}="${開いている属性.value.開いている}"]`, { display: 'flex' })

export const 重ねた箱のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    width: '440px',
    maxWidth: '100%',
    maxHeight: '100%',
    overflowY: 'auto',
    padding: '12px 16px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 見出し行のクラス = style({ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '8px' })

export const 見出しの文のクラス = style({ fontWeight: 'bold' })

export const 畳める区画のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 畳める見出しのクラス = style({ textAlign: 'left', fontWeight: 'bold' })

export const 畳める中身のクラス = style({ display: 'none', minWidth: 0 })

globalStyle(`${畳める区画のクラス}[${開いている属性.attribute}="${開いている属性.value.開いている}"] > ${畳める中身のクラス}`, { display: 'block' })
