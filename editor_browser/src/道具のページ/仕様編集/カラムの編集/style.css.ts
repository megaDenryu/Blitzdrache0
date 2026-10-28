import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const カラムの一覧のクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    gap: '8px',
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    ':empty': { display: 'none' },
})

export const カラムのチップのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'flex-start',
    gap: '6px',
    flex: '1 1 18em',
    minWidth: 0,
    padding: '6px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const チップの項目のクラス = style({ flex: '1 1 7em', minWidth: 0 })

export const チップの削除のクラス = style({ flex: '0 0 auto' })
