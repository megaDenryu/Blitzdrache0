import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../../../シェル/道具のページの契約/共通の見た目.css.ts'

export const スクロールの印 = { attribute: 'data-scrollable', value: { 流す: 'true' } } as const

export const ドロップの印 = { attribute: 'data-drag-over', value: { 上: 'true', 外: 'false' } } as const

const 区切りの線 = `1px solid ${見た目.色.線}`

export const データの表の枠のクラス = style({ width: '100%' })

globalStyle(`${データの表の枠のクラス}[${スクロールの印.attribute}="${スクロールの印.value.流す}"]`, { overflowX: 'auto' })

export const データの表のクラス = style({ width: '100%', borderCollapse: 'collapse', fontSize: 見た目.文字.小さい })

globalStyle(`${データの表の枠のクラス}[${スクロールの印.attribute}="${スクロールの印.value.流す}"] ${データの表のクラス}`, {
    width: 'max-content',
    minWidth: '100%',
})

export const 見出しセルのクラス = style({
    backgroundColor: 見た目.色.背景,
    border: 区切りの線,
    padding: '4px 6px',
    textAlign: 'left',
    verticalAlign: 'middle',
    whiteSpace: 'nowrap',
})

export const 見出しの型ラベルのクラス = style({ marginLeft: '4px', color: 見た目.色.弱い文字 })

export const 見出し削除列のクラス = style([見出しセルのクラス, { width: '1%' }])

export const データセルのクラス = style({ border: 区切りの線, padding: '4px 6px', textAlign: 'left', verticalAlign: 'top' })

export const データ削除列のクラス = style([データセルのクラス, { textAlign: 'center', verticalAlign: 'middle' }])

export const 自動IDのセルのクラス = style({
    display: 'inline-block',
    padding: '2px 6px',
    borderRadius: '4px',
    color: 見た目.色.強調,
    fontFamily: 'monospace',
    fontWeight: 'bold',
})

export const メディアの欄のクラス = style({ display: 'flex', flexDirection: 'column', gap: '4px', minWidth: 0 })

export const メディアの見本のクラス = style({
    display: 'flex',
    alignItems: 'center',
    justifyContent: 'center',
    width: '56px',
    height: '56px',
    border: `2px dashed ${見た目.色.線}`,
    borderRadius: '4px',
    backgroundColor: 見た目.色.背景,
    color: 見た目.色.弱い文字,
    fontSize: '11px',
    cursor: 'pointer',
})

globalStyle(`${メディアの見本のクラス}[${ドロップの印.attribute}="${ドロップの印.value.上}"]`, { borderColor: 見た目.色.強調 })

export const 画像の見本のクラス = style({ width: '100%', height: '100%', objectFit: 'cover', borderRadius: '2px' })

export const 音声のクラス = style({ width: '100%', minWidth: '160px', height: '32px' })

export const 表の操作欄のクラス = style({ display: 'flex', flexWrap: 'wrap', alignItems: 'center', gap: '6px', marginBlock: '4px' })

export const 集計のクラス = style({ overflowWrap: 'anywhere' })
