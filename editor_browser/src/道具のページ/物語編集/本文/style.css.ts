import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 章が無い属性 = { attribute: 'data-no-chapter', value: { 無い: 'true' } } as const

export const 本文区画のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    width: '100%',
    maxWidth: '46rem',
    minWidth: 0,
    margin: '0 auto',
})

export const 案内のクラス = style({ display: 'none', color: 見た目.色.弱い文字, lineHeight: 1.6, padding: '24px', textAlign: 'center' })

export const ブロックの列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px' })

export const 末尾のツールバーのクラス = style({ display: 'flex', justifyContent: 'center' })

const 章が無い時の本文 = `${本文区画のクラス}[${章が無い属性.attribute}="${章が無い属性.value.無い}"]`

globalStyle(`${章が無い時の本文} ${ブロックの列のクラス}`, { display: 'none' })

globalStyle(`${章が無い時の本文} ${末尾のツールバーのクラス}`, { display: 'none' })

globalStyle(`${章が無い時の本文} ${案内のクラス}`, { display: 'block' })

export const 変更先の無くなった下書きの通知欄のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    padding: '8px 12px',
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
    ':empty': { display: 'none' },
})

export const 変更先の無くなった下書きの行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 変更先の無くなった下書きの文のクラス = style({ flex: '1 1 12em', minWidth: 0, whiteSpace: 'pre-wrap', overflowWrap: 'anywhere' })
