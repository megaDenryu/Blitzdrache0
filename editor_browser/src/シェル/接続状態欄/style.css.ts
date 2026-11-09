import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 接続の表示状態 = {
    attribute: 'data-connection',
    value: { 接続している: 'connected', 切れた: 'disconnected', 再接続している: 'reconnecting' },
} as const

export const 接続状態欄のクラス = style({
    padding: `8px ${見た目.寸法.余白}`,
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
})

globalStyle(`${接続状態欄のクラス}[${接続の表示状態.attribute}="${接続の表示状態.value.接続している}"]`, { display: 'none' })

globalStyle(`${接続状態欄のクラス}[${接続の表示状態.attribute}="${接続の表示状態.value.切れた}"]`, {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

globalStyle(`${接続状態欄のクラス}[${接続の表示状態.attribute}="${接続の表示状態.value.再接続している}"]`, {
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})
