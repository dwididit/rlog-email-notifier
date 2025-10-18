#!/bin/bash
cat >> test.log << 'EOF'

2025-10-18 16:30:00 ERROR com.example.sssssDebugTest - Testing email send
java.lang.Exception: Debug test error
   at DebugTest.java:1
EOF
echo "✓ Error added to test.log"
