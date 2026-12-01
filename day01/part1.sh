sort $1 | uniq -c | sort -h | tail -3 | xargs -L1 echo | cut -d ' ' -f 2 | paste -s -d\* - | bc
