import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

const 区切りの線 = `1px solid ${見た目.色.線}`

export const 左区画のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    minWidth: 0,
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 左区画の見出しのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
    padding: '8px 12px',
    borderBottom: 区切りの線,
    fontWeight: 'bold',
})

export const 左区画の操作のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 左区画の中身のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', padding: 見た目.寸法.余白 })

export const 入力の並びのクラス = style({ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(14em, 1fr))', gap: '8px' })

export const 入力のまとまりのクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', minWidth: 0 })

export const バリアントのカード列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px' })

export const バリアントのカードのクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
})

export const バリアントの見出しのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
})

export const バリアントの見出しの操作のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const タグの枠のクラス = style({ display: 'flex', alignItems: 'center', gap: '8px', flex: '1 1 14em', minWidth: 0 })
