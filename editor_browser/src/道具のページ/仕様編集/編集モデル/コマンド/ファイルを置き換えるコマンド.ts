import type { 仕様ファイル } from '../仕様ファイル.ts'
import type { Iファイルコマンド } from './ファイルコマンド.ts'

// 検査済みのファイルで、いまのファイルを丸ごと置き換えるコマンド。JSON の読み込みが使う。
export class ファイルを置き換えるコマンド implements Iファイルコマンド {
    constructor(readonly 新しいファイル: 仕様ファイル) {}

    適用する(): 仕様ファイル {
        return this.新しいファイル
    }
}
