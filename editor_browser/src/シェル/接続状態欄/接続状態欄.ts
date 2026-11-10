import { DivC } from 'sengen-ui'
import type { シェルの接続の状態 } from '../モデル/シェルの接続の状態.ts'
import { 接続状態欄のクラス, 接続の表示状態 } from './style.css.ts'

function 状態の文(状態: シェルの接続の状態): string {
    switch (状態.種類) {
        case '接続している':
            return ''
        case '確かめていない':
            return 'エディターのプロジェクトを確かめている'
        case '別のプロジェクトにつながっている':
            return `別のプロジェクト(${状態.相手の名前})のエディターにつながっている。このページはプロジェクト(${状態.このページの名前})のもの。このページのプロジェクトのエディターにつながるまで、送らず、取得し直さない`
        case '切れた':
            return '切れた: エディターとの接続が切れている'
        case '再接続している':
            return '再接続している'
    }
}

// 接続状態欄とは、シェルの接続の状態が「接続している」でないとき(切れている・再接続している・つながった先を確かめている途中・別のプロジェクトのエディターにつながっている)に、そのことを画面の上に示す欄のことである。接続しているときは出さない。
export class 接続状態欄 extends DivC {
    constructor() {
        super({ class: 接続状態欄のクラス })
    }

    映す(状態: シェルの接続の状態): this {
        return this.setTextContent(状態の文(状態)).setAttribute(接続の表示状態.attribute, 接続の表示状態.value[状態.種類])
    }
}
