set -x

cargo install sqlx-cli --no-default-features --features sqlite

sudo apt-get -y update && \
sudo apt-get -y install sqlite3 apache2-utils