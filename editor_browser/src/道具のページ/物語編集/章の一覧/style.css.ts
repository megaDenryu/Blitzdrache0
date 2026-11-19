import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const 章の選択の属性 = { attribute: 'data-chapter-active', value: { 選択中: 'true' } } as const

export const 章の一覧のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', minWidth: 0 })

export const 章の一覧の見出しのクラス = style({ fontSize: 見た目.文字.小さい, fontWeight: 'bold', color: 見た目.色.弱い文字 })

export const 章項目の列のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const 章項目のクラス = style({
    width: '100%',
    textAlign: 'left',
    whiteSpace: 'nowrap',
    overflow: 'hidden',
    textOverflow: 'ellipsis',
})

globalStyle(`${章項目のクラス}[${章の選択の属性.attribute}="${章の選択の属性.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    backgroundColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
    fontWeight: 'bold',
})

export const 章の選択行のクラス = style({ display: 'flex', alignItems: 'center', gap: '8px' })

export const 章の選択欄のクラス = style({
    flex: '1 1 0',
    minWidth: 0,
    minHeight: 見た目.寸法.押せる高さ,
    padding: `0 ${見た目.寸法.余白}`,
    border: `1px solid ${見た目.色.線}`,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
    color: 見た目.色.文字,
    fontSize: '16px',
})
