import { style } from '@vanilla-extract/css'

export const 空き場所のクラス = style({ ':empty': { display: 'none' } })

export const 広い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', flex: '1 1 0', minHeight: 0, minWidth: 0 })

export const 広い本体のクラス = style({ display: 'flex', gap: '8px', flex: '1 1 0', minHeight: 0 })

export const 広い左の枠のクラス = style({ flex: '0 0 220px', minHeight: 0, overflowY: 'auto' })

export const 広い中央の枠のクラス = style({ flex: '1 1 0', minWidth: 0, minHeight: 0, overflowY: 'auto' })

export const 広い右の場所のクラス = style({ flex: '0 0 300px', minHeight: 0, overflowY: 'auto' })

export const 狭い配置のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', minWidth: 0 })

// 重ねて出す区画の場所は、重ねて出す区画が画面全体へ固定されて流れの外にあるため、場所自身は流れに加わらない。
export const 重ねて出す場所のクラス = style({ display: 'contents' })
