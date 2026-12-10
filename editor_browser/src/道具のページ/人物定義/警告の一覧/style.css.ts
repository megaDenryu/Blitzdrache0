import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 警告の一覧のクラス = style({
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

export const 警告の行の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 警告の行のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'flex-start',
    gap: '4px',
    minWidth: 0,
    padding: '8px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})

export const 警告の種類のクラス = style({ fontWeight: 'bold', fontSize: 見た目.文字.小さい })

export const 警告の文のクラス = style({ lineHeight: 1.6, overflowWrap: 'anywhere' })
