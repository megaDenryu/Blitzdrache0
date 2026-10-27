import { style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 登場人物の中身のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 名簿の並びのクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 登場人物の行のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 名前の行のクラス = style({ display: 'flex', alignItems: 'center', gap: '8px' })

export const 名簿の案内のクラス = style({ color: 見た目.色.弱い文字, lineHeight: 1.6, ':empty': { display: 'none' } })
