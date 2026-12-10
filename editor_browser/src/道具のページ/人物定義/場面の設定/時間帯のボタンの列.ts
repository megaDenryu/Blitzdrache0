import { DivC } from 'sengen-ui'
import { 時間帯のボタン } from './時間帯のボタン.ts'
import { 時間帯の列のクラス } from './style.css.ts'

// 時間帯のボタンの列とは、進行の定義の時間帯の名前と、場面の条件に書かれた定義に無い名前を、時間帯のボタンで並べた列のことである。
// 映し直すときは、ボタンの数を末尾で合わせ、中身だけを書き換える。
export class 時間帯のボタンの列 extends DivC {
    private readonly ボタンList: 時間帯のボタン[] = []

    constructor(private readonly 押した: (名前: string) => void) {
        super({ class: 時間帯の列のクラス })
    }

    映す(進行の定義の時間帯list: readonly string[], 条件の時間帯list: readonly string[], 使えるか: boolean): void {
        const 定義に無い名前List = 条件の時間帯list.filter((名前) => !進行の定義の時間帯list.includes(名前))
        while (this.ボタンList.length < 進行の定義の時間帯list.length + 定義に無い名前List.length) this.ボタンを足す()
        while (this.ボタンList.length > 進行の定義の時間帯list.length + 定義に無い名前List.length) this.ボタンList.pop()?.delete()
        進行の定義の時間帯list.forEach((名前, 位置) => this.ボタンList[位置].映す(名前, 条件の時間帯list.includes(名前), true, 使えるか))
        定義に無い名前List.forEach((名前, 位置) => this.ボタンList[進行の定義の時間帯list.length + 位置].映す(名前, true, false, 使えるか))
    }

    private ボタンを足す(): void {
        const ボタン = new 時間帯のボタン(this.押した)
        this.ボタンList.push(ボタン)
        this.child(ボタン)
    }
}
