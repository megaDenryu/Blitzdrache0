import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 場所が隠れる属性 = { attribute: 'data-place-hidden', value: { 隠れる: 'true' } } as const

// 区画の場所とは、表示の切り替えで出し入れする区画を入れる枠のことである。
export const 区画の場所のクラス = style({ minWidth: 0 })

globalStyle(`${区画の場所のクラス}[${場所が隠れる属性.attribute}="${場所が隠れる属性.value.隠れる}"]`, { display: 'none' })

// 上端は固定であり、縦に並べた区画(上端の欄・表示の切り替え・知らせ)の高さは中身で決まる。
export const 上端の場所のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '0 0 auto', minWidth: 0 })

// 広い画面は、左にエディタ領域、右に右サイドバーを置く。スクロールするのは、エディタ領域の人物の欄と会話の区画、右サイドバーだけである。
export const 広い画面の配置のクラス = style({ display: 'flex', gap: '12px', flex: '1 1 0', minHeight: 0, minWidth: 0 })

export const 広い画面のエディタ領域のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '1 1 0', minHeight: 0, minWidth: 0 })

export const 広い画面の右サイドバーのクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '0 0 320px', minHeight: 0, overflowY: 'auto' })

export const 広い画面の人物の欄の場所のクラス = style({ flex: '1 1 0', minHeight: 0, overflowY: 'auto' })

// 進行の表は固定である。表が大きくても、会話の区画の高さを全部は使わないように、高さに上限を置き、はみ出す分は表の中でスクロールする。
export const 広い画面の進行の表の場所のクラス = style({ flex: '0 0 auto', maxHeight: '45%', overflow: 'auto' })

export const 広い画面の会話の区画の場所のクラス = style({ flex: '1 1 0', minHeight: 0, overflowY: 'auto' })

// 狭い画面は1列にし、上から順に区画を並べる。右サイドバーの中身は、エディタ領域の中身の下へ並べる(畳まない)。
export const 狭い画面の配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', minWidth: 0 })

export const 知らせの表示の属性 = { attribute: 'data-notice-visible', value: { 表示: 'true' } } as const

// 知らせ欄とは、利用者の目に付く上端に、注意の色で出す1行の欄のことである。出す文が無い間は何も表示しない。
export const 知らせ欄のクラス = style({
    display: 'none',
    flexWrap: 'wrap',
    alignItems: 'center',
    gap: '8px',
    padding: '4px 8px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    fontSize: 見た目.文字.小さい,
})

globalStyle(`${知らせ欄のクラス}[${知らせの表示の属性.attribute}="${知らせの表示の属性.value.表示}"]`, { display: 'flex' })

export const 下書きの行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px', overflowWrap: 'anywhere' })
