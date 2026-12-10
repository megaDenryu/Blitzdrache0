import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 声の印の属性 = {
    attribute: 'data-voice',
    value: { 有る: 'present', 無い: 'absent', 分からない: 'unknown' },
} as const

export const 会話の区画のクラス = style({ display: 'flex', flexDirection: 'column', gap: '12px', minWidth: 0 })

export const 案内のクラス = style({ color: 見た目.色.弱い文字, lineHeight: 1.7, overflowWrap: 'anywhere' })

export const 会話の列のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '8px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

globalStyle(`${会話の列のクラス}[hidden]`, { display: 'none' })

export const 列の見出しのクラス = style({ fontWeight: 'bold', fontSize: 見た目.文字.本文 })

export const 説明のクラス = style({ color: 見た目.色.弱い文字, fontSize: 見た目.文字.小さい, lineHeight: 1.6, overflowWrap: 'anywhere' })

export const 行の欄の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 行の欄のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    gap: '4px',
    minWidth: 0,
    padding: '8px',
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
})

export const 行の見出しのクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '8px' })

export const 行の名前のクラス = style({ fontWeight: 'bold' })

export const 声の印のクラス = style({ padding: '2px 8px', borderRadius: 見た目.寸法.角丸, fontSize: 見た目.文字.小さい, border: `1px solid ${見た目.色.線}` })

globalStyle(`${声の印のクラス}[${声の印の属性.attribute}="${声の印の属性.value.有る}"]`, { color: 見た目.色.文字, fontWeight: 'bold' })

globalStyle(`${声の印のクラス}[${声の印の属性.attribute}="${声の印の属性.value.無い}"]`, { color: 見た目.色.弱い文字 })

globalStyle(`${声の印のクラス}[${声の印の属性.attribute}="${声の印の属性.value.分からない}"]`, { backgroundColor: 見た目.色.注意の面, color: 見た目.色.注意の文字 })

export const 話者の行のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'flex-end', gap: '8px', minWidth: 0 })

export const 話者の欄の枠のクラス = style({ flex: '1 1 12rem', minWidth: 0 })

export const 話者の候補欄のクラス = style({
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
    maxWidth: '100%',
})

export const 行を足す欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0, paddingTop: '8px', borderTop: `1px dashed ${見た目.色.線}` })

export const 足す文の欄のクラス = style({
    width: '100%',
    minWidth: 0,
    padding: '8px',
    fontFamily: 'inherit',
    fontSize: '16px',
    lineHeight: 1.7,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
    color: 見た目.色.文字,
    resize: 'vertical',
})
