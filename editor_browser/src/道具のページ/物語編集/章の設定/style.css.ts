import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 章が選ばれていない属性 = { attribute: 'data-no-selected-chapter', value: { 選ばれていない: 'true' } } as const

export const 章の設定のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 章の設定の内容のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 章の設定の案内のクラス = style({ display: 'none', color: 見た目.色.弱い文字, lineHeight: 1.6 })

const 章が選ばれていない時の設定 = `${章の設定のクラス}[${章が選ばれていない属性.attribute}="${章が選ばれていない属性.value.選ばれていない}"]`

globalStyle(`${章が選ばれていない時の設定} > ${章の設定の内容のクラス}`, { display: 'none' })

globalStyle(`${章が選ばれていない時の設定} > ${章の設定の案内のクラス}`, { display: 'block' })

export const 欄の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 確認待ちの属性 = { attribute: 'data-confirming', value: { 確認待ち: 'true' } } as const

export const 章を消すボタンのクラス = style({ alignSelf: 'flex-start', borderColor: 見た目.色.危険の文字, color: 見た目.色.危険の文字 })

globalStyle(`${章を消すボタンのクラス}[${確認待ちの属性.attribute}="${確認待ちの属性.value.確認待ち}"]`, {
    backgroundColor: 見た目.色.危険の面,
    fontWeight: 'bold',
})
