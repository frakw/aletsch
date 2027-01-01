# 隱私與安全

[← 回到首頁](../README.md) · [English](en/privacy.md)

## 你的資料

- 備份檔只存在你的電腦或手機上，aletsch 不會上傳。如果你把它放在會自動同步到雲端的資料夾，同步軟體仍會上傳。
- aletsch 不會回報使用情形，也不會檢查更新。預設情況下，aletsch 不連網路。Android App 沒有網路權限，也關閉了 Android 的自動雲端備份。
- aletsch 只看 LINE 的畫面，不讀取 LINE 的資料庫或檔案。
- 備份檔沒有加密，拿得到檔案的人都能閱讀。

**aletsch 只有在一種情況下會送出聊天內容**：你自己用 `--ocr http://…` 指定了辨識服務。這時聊天畫面會送到那個位址，用 `http://` 時傳輸沒有加密，請只用自己電腦或信任的區域網路上的服務。

## 截圖

aletsch 會截圖來核對文字，用完就丟。Mac 會短暫產生一個暫存檔，讀完立刻刪除。下面的情況會留下檔案：

- 你勾選了「同時保留聊天畫面」，或使用 `--keep-screens`。圖片會存進備份資料夾；備份中途失敗時，已經存下的圖片也可能留著。
- 你使用了除錯功能，例如環境變數 `ALETSCH_SIGHT_KEEP`、`ALETSCH_IPAD_KEEP` 或診斷指令。它們會存下截圖或聊天文字，請不要直接公開這些檔案。

## 它會對 LINE 做什麼

它會捲動你打開的聊天，需要時按 LINE 的「跳到最新訊息」按鈕。它不打字、不傳送，也不點開訊息、照片或連結。

唯一會更改 LINE 設定的，是你主動使用[更換聊天背景](picture-mode.md#自動換成單色背景)的功能。

## 帳號風險

用程式操作 LINE 可能違反服務條款。LINE 可能限制功能、把你從裝置登出，甚至停用帳號。我們無法保證帳號不受影響。

## 用完後收回權限

| 平台 | 怎麼做 |
|---|---|
| Mac | 到「系統設定 → 隱私權與安全性」，關掉「輔助使用」和「螢幕與系統錄音」 |
| Windows | 沒有額外授權，不必處理 |
| Android（接電腦） | 先刪除手機上的小程式（見下方），再到開發人員選項選「撤銷 USB 偵錯授權」，並關掉「USB 偵錯」 |
| iPad | 刪除名為 Look 的 App，關掉「開發者模式」 |
| Android App | 關掉 Aletsch 的無障礙服務就可以了。**解除安裝會一併刪除 App 裡的備份**，請先把需要的備份匯出 |

接電腦備份時，aletsch 會在手機放一個加快讀取的小程式。它只在備份時執行，但備份後檔案會留在手機上。想刪除的話，趁手機還接著電腦、「USB 偵錯」還開著時，在 `platform-tools` 資料夾執行下面這行（Mac 是 `./adb`）：

```
adb shell rm /data/local/tmp/aletsch-helper.dex
```

不想放的話，執行前設定環境變數 `ALETSCH_NO_HELPER=1`。

## 核對下載的檔案

Windows 和 Mac 版沒有付費的數位簽章，所以系統無法確認發行者。[下載頁](https://github.com/frakw/aletsch/releases/latest)列出每個檔案的 SHA-256，你可以自己算一次，比對是否相同：

```
shasum -a 256 aletsch-macos-arm64.tar.gz                  # Mac
Get-FileHash aletsch-windows-x64.zip -Algorithm SHA256    # Windows PowerShell
```
