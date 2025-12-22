<div align="center">
    <img width="256" height="256" alt="logo" src="./assets/app.ico" />
</div>

# I Wanna Lock Keyboard

A simple tool for locking the keyboard or mouse when you don't want them to be accidentally touched.

一个简单的工具，用于在不想误触时锁定键盘或鼠标。

## Usage

![screenshot](./assets/screenshot.png)

Click the corresponding button, and the keyboard will lock immediately, while the mouse will lock after a 3-second countdown. Click the gear icon to set a shortcut key for unlocking the mouse.

点击对应按钮，键盘将立即锁定，鼠标将在3秒倒计时后锁定。点击齿轮图标可设置解锁鼠标的快捷键。

By default, the shortcut to unlock the mouse is Ctrl+Alt+Q.

默认情况下，解锁鼠标的快捷键是 Ctrl + Alt + Q。

## Limitation

If the keyboard or mouse cannot be intercepted in some applications, please run the program with administrator privileges.

如果在某些应用程序中无法拦截键盘或鼠标，请以管理员权限运行此程序。

This program uses the WH_KEYBOARD_LL hook for keyboard interception. Due to Windows system security policies, certain shortcut keys processed by the system at a higher privilege level (such as Ctrl + Alt + Delete, Win + L) cannot be intercepted.

本程序使用 WH_KEYBOARD_LL 钩子进行键盘拦截。由于 Windows 系统安全策略，某些由系统在更高权限级别处理的快捷键（例如 Ctrl + Alt + Delete、Win + L）无法被拦截。

## Security Note

If your antivirus software reports this program as a threat, please consider adding it to the exclusion list. You can audit the source code and compile it from source if you have concerns.

如果您的杀毒软件将此程序报告为威胁，请考虑将其添加到排除列表中。如果您有所疑虑，可以自行审计源代码并从源代码进行编译。
