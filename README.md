# 欧路词典命令行工具

在终端或 Codex 中管理欧路词典的生词本、单词和笔记。命令名是 `eudic`，仓库名是 `eudic-cli`。

发布包同时提供命令行工具和 Codex 插件。插件包含 `eudic` 技能和预置的 `eudic` 可执行文件。

## 安装

### 让 Codex 安装

打开 Codex，发送下面的消息。

> 请按 https://github.com/gameofby/eudic-cli/blob/main/INSTALL.md 安装欧路词典命令行工具。运行 `eudic help`，然后打开私密输入框，让我保存欧路词典授权码。

### 使用终端安装

```sh
installer="$(mktemp)" && curl -fsSL https://raw.githubusercontent.com/gameofby/eudic-cli/main/install.sh -o "$installer" && sh "$installer"
```

安装脚本会下载并校验最新发布包，安装 `eudic` 和 Codex 插件。完成后打开新的终端窗口，运行：

```sh
eudic --version
eudic help
```

如只需命令行工具，请添加 `--cli-only`。也可以直接下载[最新发布包](https://github.com/gameofby/eudic-cli/releases/latest)。

## 授权

1. 打开[欧路词典授权页面](https://my.eudic.net/OpenAPI/Authorization)。
2. 登录并选择 **获取授权**，然后复制完整授权码。
3. 在终端运行 `eudic auth login`。
4. 将授权码粘贴到 macOS 私密输入框，选择 **Save**。
5. 运行 `eudic auth status`，确认输出 `{"authenticated": true}`。

授权码会保存到 macOS 钥匙串。第一次询问时，请允许 `/usr/bin/security` 访问，并选择 **始终允许**。以后运行命令不需要重复输入授权码。

不要把授权码发送到聊天、截图、命令参数或日志。

## 在 Codex 中使用

插件安装后，让 Codex 先运行：

```sh
eudic help
```

然后直接提出任务，例如：

> 从我的默认英语生词本里选五个词，逐个考我，等我回答后给出释义和例句。

> 把 `serendipity` 加入默认生词本。如果它已有笔记，先给我看。

Codex 和终端使用同一个 macOS 钥匙串授权。

## 常用命令

```sh
# 查看生词本
eudic studylists list

# 查看默认生词本中的单词
eudic words list 0 --page 0 --page-size 25

# 查询、添加、删除单词
eudic words get hello
eudic words add 0 hello "take action"
eudic words remove 0 hello "take action"

# 查看、保存、删除笔记
eudic notes get hello
eudic notes save hello "A common greeting"
eudic notes delete hello
```

`0` 表示默认生词本。其他生词本的 ID 可从 `eudic studylists list` 获取。

使用 `--language en`、`fr`、`de` 或 `es` 选择英语、法语、德语或西班牙语。

```sh
eudic --language fr studylists list
eudic words save --help
```

命令返回 JSON。成功退出码为 `0`，运行时错误为 `1`，参数错误为 `2`。

## 更新与卸载

再次运行安装命令即可更新。钥匙串中的授权码会保留。

```sh
rm "$HOME/.local/bin/eudic"
codex plugin remove eudic
codex plugin marketplace remove eudic-releases
rm -r "$HOME/.local/share/eudic"
```

如需删除授权码，请打开 **钥匙串访问**，删除服务 `eudic-cli`、账户 `api.frdic.com` 的项目。
