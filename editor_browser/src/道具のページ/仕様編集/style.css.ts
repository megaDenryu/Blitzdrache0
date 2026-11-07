import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../シェル/道具のページの契約/共通の見た目.css.ts'

// ファイルにシートが1枚も無いとき、配置の根に付ける印。シートを足す操作だけを出し、ほかの区画を隠すために使う。
export const シートが無い印 = { attribute: 'data-no-sheet', value: { 無い: 'true' } } as const

export const シートがあるときだけのクラス = style({})

export const シートが無いときだけのクラス = style({ display: 'none' })

const シートが無い時の根 = `[${シートが無い印.attribute}="${シートが無い印.value.無い}"]`

globalStyle(`${シートが無い時の根} ${シートがあるときだけのクラス}`, { display: 'none' })

globalStyle(`${シートが無い時の根} ${シートが無いときだけのクラス}`, { display: 'block' })

export const 空き場所のクラス = style({ ':empty': { display: 'none' } })

export const 広い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '1 1 0', minHeight: 0, minWidth: 0 })

export const 広い本体のクラス = style({ display: 'flex', gap: '8px', flex: '1 1 0', minHeight: 0 })

export const 広い左の枠のクラス = style({ flex: '1 1 0', minWidth: 0, minHeight: 0, overflowY: 'auto' })

export const 広い右の場所のクラス = style({ flex: '0 0 360px', minHeight: 0, overflowY: 'auto' })

export const 狭い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', minWidth: 0 })

export const 案内のクラス = style({ color: 見た目.色.弱い文字, lineHeight: 1.6 })

export const ラベルのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })
