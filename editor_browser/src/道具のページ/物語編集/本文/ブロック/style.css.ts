import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 文のブロックのクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 文の入力欄のクラス = style({
    width: '100%',
    minHeight: 見た目.寸法.押せる高さ,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
    color: 見た目.色.文字,
    fontFamily: 'inherit',
    fontSize: '16px',
    lineHeight: 1.7,
    resize: 'none',
    overflow: 'hidden',
    ':focus': { outline: 'none', borderColor: 見た目.色.強調 },
})

export const 話者の選択欄のクラス = style({
    width: '100%',
    maxWidth: '16rem',
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
    fontWeight: 'bold',
})

export const ブロックの操作帯のクラス = style({ display: 'flex', flexWrap: 'wrap', gap: '8px' })

export const 場面区切りの行のクラス = style({
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    '::before': { content: '""', flex: 1, borderTop: `1px dashed ${見た目.色.線}` },
    '::after': { content: '""', flex: 1, borderTop: `1px dashed ${見た目.色.線}` },
})

export const 場面区切りの札のクラス = style({ flex: '0 0 auto', color: 見た目.色.弱い文字, fontSize: 見た目.文字.小さい })
