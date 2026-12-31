# 備份檔格式

[← 回到首頁](../README.md) · [English](README.en.md)

每次備份會產生兩個檔案，檔名是聊天的名稱：

- [`example.txt`](example.txt)：給人閱讀，格式和 LINE 的「傳送聊天記錄」相近。
- [`example.json`](example.json)：給程式讀取，資訊較完整。

範例裡的聊天和人名都是虛構的，並刻意做成「沒有讀完整」的樣子。

## TXT

每則訊息一行，依序是時間、傳送者、內容，中間用 Tab 隔開。每一天前面有一行日期。

- 你自己的訊息會寫成「我」，可以用 `--me` 更改。
- 照片、貼圖等會寫成 `[照片]`、`[貼圖]`。
- 如果標題下面有「不完整」，代表沒有讀到聊天開頭，或中間有地方接不上。
- 「某某加入聊天」這類通知沒有傳送者。LINE 的畫面沒有顯示它的時間，所以這裡寫的是前一則訊息的時間。
- 你自己收回的訊息不會寫進 TXT，但 JSON 裡有。

## JSON

### 整份備份

| 欄位 | 意思 |
|---|---|
| `format` | 格式版本，目前是 `aletsch-transcript/2` |
| `source` | 來源：`line-windows`、`line-mac`、`line-android`（接電腦）、`line-android-app` |
| `title` | 聊天名稱 |
| `reached_start` | 是否確定讀到整個聊天的開頭。電腦版 LINE 無法得知手機上還有沒有更早的訊息，所以一律是 `false` |
| `ended` | 停下的原因，見下表 |
| `read_back_to` | 沒有讀到開頭時，最早讀到哪一天 |
| `gaps` | 有幾處接不上，那裡可能少了訊息 |
| `kind` | 聊天種類，使用 `--chat-kind` 才有 |
| `screens` | 存放畫面的資料夾，使用 `--keep-screens` 才有 |
| `lines` | 所有訊息，由舊到新 |

### 每則訊息

| 欄位 | 意思 |
|---|---|
| `date`、`time` | 日期和時間。通知沒有 `time` |
| `sender` | 傳送者。空字串是你自己，`null` 是 LINE 沒有說明是誰。通知沒有這個欄位 |
| `text` | 訊息內容 |
| `seen` | 核對分數，0 到 100 |
| `cut` | `true` 代表 LINE 只顯示了開頭，後面還有內容 |
| `screens` | 看得到這則訊息的圖片，使用 `--keep-screens` 才有 |

### 核對分數 `seen`

代表這則訊息有多少字也在截圖裡看到了。`100` 是全部看到。它不是整份備份的正確率。

**分數低不代表內容有錯。** `text` 來自 LINE，通常是正確的；分數低多半是截圖辨識沒讀好，例如網址或表情符號。沒有 `seen` 代表這則訊息沒有核對。

### 停下的原因 `ended`

| 值 | 意思 |
|---|---|
| `beginning` | 讀到聊天開頭 |
| `this_computer` | 這台電腦的 LINE 沒有更早的訊息，手機上可能還有 |
| `since` | 讀到 `--since` 指定的日期 |
| `time` | 到了 `--minutes` 設定的時間 |
| `stopped` | 使用者停止 |
| `memory` | LINE 的記憶體快滿了 |
| `lines` | 達到 Android App 一次能讀的數量 |
| `left` | 離開了聊天，或 LINE 已關閉 |
| `stuck` | 畫面捲不動 |
| `words` | 看不懂日期或時間的寫法 |
| `failed` | 發生錯誤 |

## 從第 1 版格式升級

`aletsch-transcript/1` 會替通知填上前一則訊息的時間，第 2 版不再寫出 `time`。讀取 JSON 的程式要能處理沒有這個欄位的情況。
