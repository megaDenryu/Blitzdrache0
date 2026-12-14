import type { 人物定義の表示用の素データ } from '../../../生成/人物定義.ts'
import type { 人物定義のページの状態 } from '../ページの状態/index.ts'
import { 上端の欄 } from '../上端の欄/上端の欄.ts'
import { 会話の区画 } from '../会話/会話の区画.ts'
import { 場面の一覧 } from '../場面の一覧/場面の一覧.ts'
import { 場面の設定 } from '../場面の設定/場面の設定.ts'
import { 人物の欄 } from '../人物の欄/人物の欄.ts'
import { 知らない区切りの一覧 } from '../知らない区切りの一覧/知らない区切りの一覧.ts'
import { 表示の切り替え } from '../表示の切り替え/表示の切り替え.ts'
import { 警告の一覧 } from '../警告の一覧/警告の一覧.ts'
import { 進行の表 } from '../進行の表/進行の表.ts'
import { 変更先の無くなった下書きの欄 } from './変更先の無くなった下書きの欄.ts'
import { 操作を送らなかった知らせ欄 } from './操作を送らなかった知らせ欄.ts'
import { 区画の場所 } from './区画の場所.ts'
import { 上端の場所のクラス } from './style.css.ts'

// 人物定義の部品群とは、広い画面と狭い画面の2つの配置が共通して使う、区画の部品を1組作り、場所へ入れて、最後に映した素データを映す係のことである。
// 場所は、表示の切り替えで出し入れする単位である。「人物」の表示は人物の欄の場所と知らない区切りの場所、「会話」の表示は進行の表・会話の区画・場面の一覧・場面の設定・警告の一覧の場所を出す。
// 上端の場所(上端の欄・表示の切り替え・知らせ)は、どちらの表示でも出す。2つの配置は、場所をどこへ置くかだけを決め、場所の中身を知らない。
export class 人物定義の部品群 {
    readonly 上端の場所 = new 区画の場所().addClass(上端の場所のクラス)
    readonly 人物の欄の場所 = new 区画の場所()
    readonly 知らない区切りの場所 = new 区画の場所()
    readonly 進行の表の場所 = new 区画の場所()
    readonly 会話の区画の場所 = new 区画の場所()
    readonly 場面の一覧の場所 = new 区画の場所()
    readonly 場面の設定の場所 = new 区画の場所()
    readonly 警告の一覧の場所 = new 区画の場所()
    private readonly 上端の欄: 上端の欄
    private readonly 表示の切り替え: 表示の切り替え
    private readonly 知らせ欄: 操作を送らなかった知らせ欄
    private readonly 下書きの欄: 変更先の無くなった下書きの欄
    private readonly 人物の欄: 人物の欄
    private readonly 知らない区切りの一覧: 知らない区切りの一覧
    private readonly 進行の表: 進行の表
    private readonly 会話の区画: 会話の区画
    private readonly 場面の一覧: 場面の一覧
    private readonly 場面の設定: 場面の設定
    private readonly 警告の一覧: 警告の一覧

    constructor(private readonly 状態: 人物定義のページの状態) {
        this.上端の欄 = new 上端の欄(状態)
        this.表示の切り替え = new 表示の切り替え(状態)
        this.知らせ欄 = new 操作を送らなかった知らせ欄(状態)
        this.下書きの欄 = new 変更先の無くなった下書きの欄(状態)
        this.人物の欄 = new 人物の欄(状態)
        this.知らない区切りの一覧 = new 知らない区切りの一覧(状態)
        this.進行の表 = new 進行の表(状態)
        this.会話の区画 = new 会話の区画(状態)
        this.場面の一覧 = new 場面の一覧(状態)
        this.場面の設定 = new 場面の設定(状態)
        this.警告の一覧 = new 警告の一覧(状態)
        this.上端の場所.childs([this.上端の欄, this.表示の切り替え, this.知らせ欄, this.下書きの欄])
        this.人物の欄の場所.child(this.人物の欄)
        this.知らない区切りの場所.child(this.知らない区切りの一覧)
        this.進行の表の場所.child(this.進行の表)
        this.会話の区画の場所.child(this.会話の区画)
        this.場面の一覧の場所.child(this.場面の一覧)
        this.場面の設定の場所.child(this.場面の設定)
        this.警告の一覧の場所.child(this.警告の一覧)
    }

    映す(素データ: 人物定義の表示用の素データ): void {
        this.表示を映す()
        this.上端の欄.映す(素データ)
        this.表示の切り替え.映す()
        this.知らせ欄.映す()
        this.下書きの欄.映す()
        this.人物の欄.映す(素データ)
        this.知らない区切りの一覧.映す(素データ)
        this.進行の表.映す(素データ)
        this.会話の区画.映す(素データ)
        this.場面の一覧.映す(素データ)
        this.場面の設定.映す(素データ)
        this.警告の一覧.映す(素データ)
    }

    // 名前の欄へ入力位置を置けたか。
    名前の欄へ入力位置を置く(): boolean {
        return this.人物の欄.名前の欄へ入力位置を置く()
    }

    private 表示を映す(): void {
        const 会話か = this.状態.表示() === '会話'
        const 人物の場所List = [this.人物の欄の場所, this.知らない区切りの場所]
        const 会話の場所List = [this.進行の表の場所, this.会話の区画の場所, this.場面の一覧の場所, this.場面の設定の場所, this.警告の一覧の場所]
        人物の場所List.forEach((場所) => 場所.表示するかを決める(!会話か))
        会話の場所List.forEach((場所) => 場所.表示するかを決める(会話か))
    }
}
