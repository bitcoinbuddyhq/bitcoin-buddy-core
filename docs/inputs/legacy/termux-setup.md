# Termux setup

Electrum daemon (P2 Wallet, including a newer tarball than `pkg`): [`docs/electrum.md`](electrum.md).

## Install/update basic packages

```bash
pkg update && pkg upgrade -y
pkg install proot-distro -y
```

## Install Debian inside Termux

```bash
proot-distro install debian
```

## Enter Debian

```bash
proot-distro login debian
```

## Debian/proot setup

### Update Debian

```bash
apt update && apt upgrade -y
```

### Install tools

```bash
apt install wget curl unzip tar nano -y
```

### Install Java

```bash
apt install openjdk-21-jre-headless -y
```

### Check Java

```bash
java -version
```

## Install signal-cli

### Download signal-cli

```bash
cd ~
wget https://github.com/AsamK/signal-cli/releases/download/v0.14.3/signal-cli-0.14.3.tar.gz
```

### Extract it

```bash
tar -xzf signal-cli-0.14.3.tar.gz
cd signal-cli-0.14.3
```

## Prepare data folder

Create the local Signal data directory:

```bash
mkdir -p /root/.local/share/signal-cli/data
chmod -R 700 /root/.local/share/signal-cli
```

## Link Signal account

### Generate QR code

```bash
./bin/signal-cli link -n "android-termux"
```

### Scan the QR from Signal app

Signal app → Settings → Linked devices → Link new device

Successful output should show:

```
Associated with: +91XXXXXXXXXX
```

## Test commands

### Receive messages

```bash
./bin/signal-cli -a +91XXXXXXXXXX receive
```

### Send message

```bash
./bin/signal-cli -a +91XXXXXXXXXX send -m "test from signal-cli" +91YYYYYYYYYY
```

## Later usage

Every time you reopen Termux:

```bash
proot-distro login debian
cd ~/signal-cli-0.14.3
```

Then send/receive using the same commands above.
