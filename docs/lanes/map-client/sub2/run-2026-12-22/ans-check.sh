#!/bin/bash
cd /home/claude/homm3 || exit 1
mv original-data /home/claude/original-data.aside
trap 'mv /home/claude/original-data.aside /home/claude/homm3/original-data' EXIT
/home/claude/bin/bld clients/scripts/check.sh > /home/claude/briefs/ans-logs/check.log 2>&1; echo "check $?"
