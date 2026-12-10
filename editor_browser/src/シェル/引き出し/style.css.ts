import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 開閉の状態 = {
    attribute: 'data-open',
    value: { 開いている: 'true', 閉じている: 'false' },
} as const

export const 引き出しのクラス = style({
    position: 'fixed',
    inset: 0,
    zIndex: 10,
    pointerEvents: 'none',
    visibility: 'hidden',
    transition: 'visibility 0s linear 0.2s',
})

export const 背景幕のクラス = style({
    position: 'absolute',
    inset: 0,
    backgroundColor: 'rgba(0, 0, 0, 0.45)',
    opacity: 0,
    transition: 'opacity 0.2s ease',
})

// パネルは縦に使い切る。中身のエクスプローラーが縦の残りを埋め、木の領域だけがスクロールする。開いているファイルの一覧は、増えうるので自分でスクロールする(ファイルタブバーのクラス)。
export const パネルのクラス = style({
    position: 'absolute',
    top: 0,
    bottom: 0,
    left: 0,
    display: 'flex',
    flexDirection: 'column',
    width: 'min(86vw, 360px)',
    overflow: 'hidden',
    backgroundColor: 見た目.色.面,
    borderRight: `1px solid ${見た目.色.線}`,
    transform: 'translateX(-100%)',
    transition: 'transform 0.2s ease',
})

globalStyle(`${引き出しのクラス}[${開閉の状態.attribute}="${開閉の状態.value.開いている}"]`, {
    pointerEvents: 'auto',
    visibility: 'visible',
    transition: 'visibility 0s',
})

globalStyle(`${引き出しのクラス}[${開閉の状態.attribute}="${開閉の状態.value.開いている}"] > ${背景幕のクラス}`, { opacity: 1 })

globalStyle(`${引き出しのクラス}[${開閉の状態.attribute}="${開閉の状態.value.開いている}"] > ${パネルのクラス}`, { transform: 'translateX(0)' })
