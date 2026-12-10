import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 場面の一覧のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 一覧の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 補足のクラス = style({ fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字, lineHeight: 1.6, overflowWrap: 'anywhere' })

export const 足す帯のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', alignItems: 'flex-start' })

export const 案内の属性 = { attribute: 'data-no-scene', value: { 場面なし: 'true' } } as const

export const 場面が無い案内のクラス = style({ display: 'none', color: 見た目.色.弱い文字, lineHeight: 1.6 })

globalStyle(`${場面が無い案内のクラス}[${案内の属性.attribute}="${案内の属性.value.場面なし}"]`, { display: 'block' })

export const 操作帯のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 選んでいる場面の説明のクラス = style({ flex: '1 1 100%', fontSize: 見た目.文字.小さい, color: 見た目.色.弱い文字 })

export const 行の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 行の選択の属性 = { attribute: 'data-scene-active', value: { 選択中: 'true' } } as const

export const 行の誤りの属性 = { attribute: 'data-scene-error', value: { 誤りあり: 'true' } } as const

export const 場面の行のクラス = style({
    display: 'flex',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '4px 8px',
    width: '100%',
    height: 'auto',
    padding: '4px 12px',
    textAlign: 'left',
})

globalStyle(`${場面の行のクラス}[${行の選択の属性.attribute}="${行の選択の属性.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    borderWidth: '2px',
    fontWeight: 'bold',
})

globalStyle(`${場面の行のクラス}[${行の誤りの属性.attribute}="${行の誤りの属性.value.誤りあり}"]`, { borderStyle: 'dashed', borderColor: 見た目.色.危険の文字 })

export const 色見本のクラス = style({
    flex: '0 0 auto',
    width: '16px',
    height: '16px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: '3px',
})

export const 場面の名前のクラス = style({ flex: '0 0 auto' })

export const 居場所のクラス = style({ flex: '1 1 6rem', minWidth: 0, overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap', fontWeight: 'normal' })

export const 覆うマスの数のクラス = style({ flex: '0 0 auto', fontSize: 見た目.文字.小さい, fontWeight: 'normal', color: 見た目.色.弱い文字 })

export const 行の誤りのクラス = style({
    display: 'none',
    flex: '1 1 100%',
    padding: '2px 6px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
    fontSize: 見た目.文字.小さい,
    fontWeight: 'normal',
    overflowWrap: 'anywhere',
})

globalStyle(`${場面の行のクラス}[${行の誤りの属性.attribute}] > ${行の誤りのクラス}`, { display: 'block' })

export const 確認待ちの属性 = { attribute: 'data-confirming', value: { 確認待ち: 'true' } } as const

export const 場面を消すボタンのクラス = style({ borderColor: 見た目.色.危険の文字, color: 見た目.色.危険の文字 })

globalStyle(`${場面を消すボタンのクラス}[${確認待ちの属性.attribute}="${確認待ちの属性.value.確認待ち}"]`, {
    backgroundColor: 見た目.色.危険の面,
    fontWeight: 'bold',
})
