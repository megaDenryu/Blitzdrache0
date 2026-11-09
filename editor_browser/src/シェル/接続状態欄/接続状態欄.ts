import { DivC } from 'sengen-ui'
import type { 接続の状態 } from '../../通信/index.ts'
import { 接続状態欄のクラス, 接続の表示状態 } from './style.css.ts'

const 状態ごとの文: Record<接続の状態, string> = {
    接続している: '',
    切れた: '切れた: エディターとの接続が切れている',
    再接続している: '再接続している',
}

// 接続状態欄とは、変更の通知の接続が切れているか再接続しているかを画面の上に示す欄のことである。接続しているときは出さない。
export class 接続状態欄 extends DivC {
    constructor() {
        super({ class: 接続状態欄のクラス })
    }

    映す(状態: 接続の状態): this {
        return this.setTextContent(状態ごとの文[状態]).setAttribute(接続の表示状態.attribute, 接続の表示状態.value[状態])
    }
}
