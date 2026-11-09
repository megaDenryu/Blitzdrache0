import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

const 区切りの線 = `1px solid ${見た目.色.線}`

export const プレビューの選択の印 = { attribute: 'data-preview-active', value: { 選択中: 'true' } } as const

export const 畳んだ印 = { attribute: 'data-collapsed', value: { 畳んだ: 'true' } } as const

export const 右区画のクラス = style({
    display: 'flex',
    flexDirection: 'column',
    minWidth: 0,
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.面,
})

export const 右区画の見出しのクラス = style({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'space-between',
    gap: '8px',
    padding: '8px 12px',
    fontWeight: 'bold',
})

export const 右区画の本体のクラス = style({ display: 'flex', flexDirection: 'column', gap: '8px', padding: '0 8px 8px', minWidth: 0 })

globalStyle(`${右区画のクラス}[${畳んだ印.attribute}="${畳んだ印.value.畳んだ}"] ${右区画の本体のクラス}`, { display: 'none' })

export const プレビューのタブバーのクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px' })

export const プレビューのタブの行のクラス = style({ display: 'flex', flexWrap: 'wrap', gap: '4px' })

globalStyle(`${プレビューのタブの行のクラス}[hidden]`, { display: 'none' })

export const プレビューのタブのクラス = style({ flex: '0 0 auto', whiteSpace: 'nowrap' })

globalStyle(`${プレビューのタブのクラス}[${プレビューの選択の印.attribute}="${プレビューの選択の印.value.選択中}"]`, {
    borderColor: 見た目.色.強調,
    backgroundColor: 見た目.色.強調,
    color: 見た目.色.強調の文字,
})

export const コード表示のクラス = style({
    margin: 0,
    padding: '8px',
    maxHeight: '60vh',
    overflow: 'auto',
    border: 区切りの線,
    borderRadius: 見た目.寸法.角丸,
    backgroundColor: 見た目.色.背景,
    fontFamily: 'ui-monospace, "Cascadia Mono", Consolas, monospace',
    fontSize: 見た目.文字.小さい,
    whiteSpace: 'pre',
    userSelect: 'text',
})
