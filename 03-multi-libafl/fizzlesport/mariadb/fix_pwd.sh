#!/bin/bash

/home/main/experiments/server/build/sql/mariadbd --port=3306 --datadir=/home/main/experiments/server/data/ &
MARIADB_PID=$!
sleep 5
sudo mysql -S /tmp/mysql.sock -Bse "ALTER USER 'root'@'localhost' IDENTIFIED BY ''; CREATE DATABASE db1;"
sleep 3
kill $MARIADB_PID
sleep 5

