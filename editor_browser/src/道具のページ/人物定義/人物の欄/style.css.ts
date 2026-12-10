import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 人物の欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', minWidth: 0 })

// 区画とは、人物の欄の中の、見出し・プロフィール・つながりのまとまりを囲む枠のことである。
export const 区画のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 区画の見出しのクラス = style({ fontWeight: 'bold', fontSize: 見た目.文字.本文 })

// 動機の枠とは、動機の核と変える手を、プロフィールの欄の中でひとまとまりに見せる枠のことである。
export const 動機の枠のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px dashed ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
})

export const 行の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 行の枠のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
})

export const 行の見出しのクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 行の名前のクラス = style({ fontWeight: 'bold', overflowWrap: 'anywhere' })

export const 説明のクラス = style({ color: 見た目.色.弱い文字, fontSize: 見た目.文字.小さい, lineHeight: 1.6, overflowWrap: 'anywhere', ':empty': { display: 'none' } })

export const 操作の行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 選択欄のクラス = style({
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
    minWidth: 0,
    maxWidth: '100%',
})

export const 新しい中身の欄のクラス = style({ width: '100%', minWidth: 0, padding: '8px', fontFamily: 'inherit', lineHeight: 1.7, resize: 'vertical' })
