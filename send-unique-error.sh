#!/bin/bash

TIMESTAMP=$(date '+%Y-%m-%d %H:%M:%S')
RANDOM_ID=$RANDOM

cat >> test.log << EOF

$TIMESTAMP ERROR com.example.Service$RANDOM_ID - Unique error test #$RANDOM_ID
java.lang.RuntimeException: This is error #$RANDOM_ID
   at com.example.Service$RANDOM_ID.method(Service.java:$RANDOM_ID)
EOF

echo "✓ Unique error #$RANDOM_ID added at $TIMESTAMP"
echo "  Watch Terminal 1 for 'Email alert sent!' message"
