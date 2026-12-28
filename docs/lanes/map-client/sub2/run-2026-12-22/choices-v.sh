cd /home/claude/homm3/clients
for id in battle-won battle-mine battle-retreat battle-mine-retreat battle-garrison seat-defend-level seat-human-hero seat-human-town game-level level-up-twice; do python3 capture/h3map.py drawn --only $id 2>&1 | grep "sequences/" | cut -c1-140; done
