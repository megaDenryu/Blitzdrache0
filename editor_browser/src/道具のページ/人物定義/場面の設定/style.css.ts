import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 場面なしの属性 = { attribute: 'data-no-selected-scene', value: { 場面なし: 'true' } } as const

export const 場面の設定のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 設定の内容のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 場面が無い案内のクラス = style({ display: 'none', color: 見た目.色.弱い文字, lineHeight: 1.6 })

const 場面なしの時の設定 = `${場面の設定のクラス}[${場面なしの属性.attribute}="${場面なしの属性.value.場面なし}"]`

globalStyle(`${場面なしの時の設定} > ${設定の内容のクラス}`, { display: 'none' })

globalStyle(`${場面なしの時の設定} > ${場面が無い案内のクラス}`, { display: 'block' })

export const 設定の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 条件の欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 要約のクラス = style({ lineHeight: 1.6, overflowWrap: 'anywhere' })

export const 条件の誤りの属性 = { attribute: 'data-condition-error', value: { 誤りあり: 'true' } } as const

export const 条件の誤りのクラス = style({
    display: 'none',
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
    fontSize: 見た目.文字.小さい,
    whiteSpace: 'pre-wrap',
    overflowWrap: 'anywhere',
})

globalStyle(`${条件の誤りのクラス}[${条件の誤りの属性.attribute}="${条件の誤りの属性.value.誤りあり}"]`, { display: 'block' })

export const 選べないの属性 = { attribute: 'data-choices-unavailable', value: { 選べない: 'true' } } as const

export const 条件を選ぶ欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

globalStyle(`${条件の欄のクラス}[${選べないの属性.attribute}="${選べないの属性.value.選べない}"] > ${条件を選ぶ欄のクラス}`, { display: 'none' })

export const 欄の枠のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', minWidth: 0 })

export const 欄の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 章の選択欄のクラス = style({
    width: '100%',
    minWidth: 0,
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
})

export const 時間帯の列のクラス = style({ display: 'flex', flexWrap: 'wrap', gap: '4px' })

export const 時間帯の押下の属性 = { attribute: 'data-time-pressed', value: { 押している: 'true' } } as const

export const 時間帯の知らない名前の属性 = { attribute: 'data-time-unknown', value: { 知らない名前: 'true' } } as const

export const 時間帯のボタンのクラス = style({ overflowWrap: 'anywhere' })

globalStyle(`${時間帯のボタンのクラス}[${時間帯の押下の属性.attribute}="${時間帯の押下の属性.value.押している}"]`, {
    borderColor: 見た目.色.強調,
    backgroundColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
    fontWeight: 'bold',
})

globalStyle(`${時間帯のボタンのクラス}[${時間帯の知らない名前の属性.attribute}="${時間帯の知らない名前の属性.value.知らない名前}"]`, {
    borderStyle: 'dashed',
    borderColor: 見た目.色.危険の文字,
})
