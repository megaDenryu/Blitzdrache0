import { div, DivC } from 'sengen-ui'
import { 押せるボタン } from '../../../シェル/道具のページの契約/index.ts'
import type { 物語帳の表示用の素データ } from '../../../生成/物語編集.ts'
import type { 物語編集のページの状態 } from '../ページの状態/index.ts'
import { 名簿の案内のクラス, 登場人物の中身のクラス } from './style.css.ts'
import { 登場人物の名簿 } from './登場人物の名簿.ts'

// 登場人物の中身とは、登場人物の区画が見せる、登場人物の名簿と、登場人物を足すボタンと、登場人物がいないときの案内のことである。
// 登場人物は名前が空のまま足し、足した行の名前の欄へ名前を書く(エディターは空の名前を認める)。台詞の話者は、ここに並ぶ登場人物から選ぶ。
export class 登場人物の中身 extends DivC {
    private readonly 名簿: 登場人物の名簿
    private readonly 案内 = div({ class: 名簿の案内のクラス })

    constructor(状態: 物語編集のページの状態) {
        super({ class: 登場人物の中身のクラス })
        this.名簿 = new 登場人物の名簿(状態)
        this.childs([this.案内, this.名簿, new 押せるボタン('登場人物を足す').onClick(() => 状態.操作を渡す({ 種類: '登場人物を足す', 名前: '' }))])
    }

    映す(帳: 物語帳の表示用の素データ): void {
        this.案内.setTextContent(帳.登場人物list.length === 0 ? '登場人物がいない。足すと、台詞の話者に選べる' : '')
        this.名簿.映す(帳.登場人物list)
    }
}
