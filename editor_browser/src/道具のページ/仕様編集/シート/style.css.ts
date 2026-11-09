import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const タブの選択の印 = { attribute: 'data-tab-active', value: { 選択中: 'true' } } as const

export const シートのタブバーのクラス = style({
    display: 'flex',
    alignItems: 'center',
    gap: '8px',
    overflowX: 'auto',
    flex: '0 0 auto',
})

export const シートタブの並びのクラス = style({ display: 'flex', alignItems: 'center', gap: '4px' })

export const シートタブのクラス = style({ flex: '0 0 auto', whiteSpace: 'nowrap', fontWeight: 'bold' })

globalStyle(`${シートタブのクラス}[${タブの選択の印.attribute}="${タブの選択の印.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    backgroundColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
})

export const シートの選択行のクラス = style({ display: 'flex', alignItems: 'center', gap: '8px' })

export const シートの選択欄のクラス = style({
    flex: '1 1 0',
    minWidth: 0,
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
})

export const シートのツールバーのクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'flex-start', gap: '8px' })

export const シート名の枠のクラス = style({ flex: '1 1 14em', minWidth: 0 })
