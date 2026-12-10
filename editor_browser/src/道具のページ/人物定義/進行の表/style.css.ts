import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 表なしの属性 = { attribute: 'data-no-table', value: { 表なし: 'true' } } as const

export const 進行の表のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 表の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 案内のクラス = style({ display: 'none', color: 見た目.色.弱い文字, lineHeight: 1.6, overflowWrap: 'anywhere' })

export const 表の中身のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

const 表なしの時の表 = `${進行の表のクラス}[${表なしの属性.attribute}="${表なしの属性.value.表なし}"]`

globalStyle(`${表なしの時の表} > ${案内のクラス}`, { display: 'block' })

globalStyle(`${表なしの時の表} > ${表の中身のクラス}`, { display: 'none' })

export const 操作帯のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const マスの説明のクラス = style({ flex: '1 1 12rem', minWidth: 0, color: 見た目.色.弱い文字, overflowWrap: 'anywhere' })

export const 格子のクラス = style({ display: 'grid', gap: '2px', alignItems: 'stretch' })

export const 格子の見出しのクラス = style({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    padding: '4px',
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
    color: 見た目.色.弱い文字,
    overflowWrap: 'anywhere',
    textAlign: 'center',
})

export const マスの属性 = {
    当たる場面なし: { attribute: 'data-cell-empty', value: 'true' },
    選んでいるマス: { attribute: 'data-cell-active', value: 'true' },
    選んでいる場面との関係: { attribute: 'data-cell-cover', value: { 選ばれる: 'chosen', 隠れて合う: 'covered' } },
} as const

export const マスのクラス = style({
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
    justifyContent: 'center',
    minWidth: 0,
    padding: '2px 4px',
    border: `2px solid ${見た目.色.線}`,
    fontWeight: 'bold',
})

export const マスの隠れた場面のクラス = style({ fontSize: '11px', fontWeight: 'normal' })

globalStyle(`${マスのクラス}[${マスの属性.当たる場面なし.attribute}]`, {
    borderColor: 見た目.色.危険の文字,
    color: 見た目.色.弱い文字,
})

globalStyle(`${マスのクラス}[${マスの属性.選んでいる場面との関係.attribute}="${マスの属性.選んでいる場面との関係.value.選ばれる}"]`, {
    outline: `3px solid ${見た目.色.強調}`,
    outlineOffset: '-3px',
})

globalStyle(`${マスのクラス}[${マスの属性.選んでいる場面との関係.attribute}="${マスの属性.選んでいる場面との関係.value.隠れて合う}"]`, {
    outline: `3px dashed ${見た目.色.強調}`,
    outlineOffset: '-3px',
})

globalStyle(`${マスのクラス}[${マスの属性.選んでいるマス.attribute}]`, {
    boxShadow: `inset 0 0 0 4px ${見た目.色.文字}`,
})
