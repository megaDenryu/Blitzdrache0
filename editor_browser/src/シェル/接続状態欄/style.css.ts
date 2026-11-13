import { globalStyle, style } from '@vanilla-extract/css'
import { 見た目 } from '../道具のページの契約/共通の見た目.css.ts'

export const 接続の表示状態 = {
    attribute: 'data-connection',
    value: {
        接続している: 'connected',
        確かめていない: 'verifying',
        別のプロジェクトにつながっている: 'other-project',
        切れた: 'disconnected',
        再接続している: 'reconnecting',
    },
} as const

export const 接続状態欄のクラス = style({
    padding: `8px ${見た目.寸法.余白}`,
    fontSize: 見た目.文字.小さい,
    fontWeight: 'bold',
})

// 欄は、接続している間は出さない。つながった先を確かめている途中は、再接続している間と同じく注意の色にし、切れたときと別のプロジェクトにつながったときは危険の色にする。
function 状態に当たる欄の指定(...状態List: (keyof typeof 接続の表示状態.value)[]): string {
    return 状態List.map((状態) => `${接続状態欄のクラス}[${接続の表示状態.attribute}="${接続の表示状態.value[状態]}"]`).join(', ')
}

globalStyle(状態に当たる欄の指定('接続している'), { display: 'none' })

globalStyle(状態に当たる欄の指定('切れた', '別のプロジェクトにつながっている'), {
    backgroundColor: 見た目.色.危険の面,
    color: 見た目.色.危険の文字,
})

globalStyle(状態に当たる欄の指定('再接続している', '確かめていない'), {
    backgroundColor: 見た目.色.注意の面,
    color: 見た目.色.注意の文字,
})
