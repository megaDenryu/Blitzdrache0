import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 知らない区切りの一覧のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 見出しのクラス = style({ fontWeight: 'bold', fontSize: 見た目.文字.本文 })

export const 説明のクラス = style({ color: 見た目.色.弱い文字, fontSize: 見た目.文字.小さい, lineHeight: 1.6, overflowWrap: 'anywhere' })

export const 項目の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 項目のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
})

export const 区切りの名前のクラス = style({ fontWeight: 'bold', overflowWrap: 'anywhere' })

// 書かれた文字は、書かれたとおりの改行と空白で、折り返しながら出す。長いときは枠の中でスクロールする。
export const 書かれた文字のクラス = style({
    margin: 0,
    maxHeight: '16rem',
    overflow: 'auto',
    whiteSpace: 'pre-wrap',
    overflowWrap: 'anywhere',
    fontFamily: 'monospace',
    fontSize: 見た目.文字.小さい,
    lineHeight: 1.5,
})
