import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const キー割り当ての中身のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 行の並びのクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 割り当ての行のクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 0',
    borderBottom: `1px solid ${見た目.色.線}`,
})

export const 操作名のクラス = style({ flex: '1 1 12em', minWidth: 0 })

export const キー表示のクラス = style({ color: 見た目.色.強調, fontFamily: 'monospace', whiteSpace: 'nowrap' })

export const 知らせのクラス = style({ minHeight: '1em', fontSize: 見た目.文字.小さい, color: 見た目.色.注意の文字, ':empty': { display: 'none' } })
