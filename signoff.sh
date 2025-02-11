#!/bin/bash

name=$(jj config get user.name)
email=$(jj config get user.email)

exec signoff "$name <$email>" "$@"
