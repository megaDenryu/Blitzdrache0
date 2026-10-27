import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

const 区切りの線 = `1px solid ${見た目.色.線}`

export const 値オブジェクト一覧のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    padding: '8px',
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
})

export const 値オブジェクト一覧の見出しのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
    fontWeight: 'bold',
})

export const 値オブジェクトのチップの並びのクラス = style({ display: 'flex', flexWrap: 'wrap', gap: '8px', ':empty': { display: 'none' } })

export const 値オブジェクトのチップのクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'flex-start',
    gap: '6px',
    flex: '1 1 18em',
    minWidth: 0,
    padding: '6px',
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const チップの項目のクラス = style({ flex: '1 1 7em', minWidth: 0 })

export const チップの削除のクラス = style({ flex: '0 0 auto' })
