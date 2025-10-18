#[cfg(test)]
mod integration_tests {
    use crate::parser::LogParser;

    #[test]
    fn test_detect_stacktrace() {
        let lines = vec![
            "2025-10-18 12:40:17 ERROR com.example.OrderService - Failed to process order",
            "java.lang.NullPointerException",
            "   at com.example.OrderService.process(OrderService.java:67)",
        ];

        let mut parser = LogParser::new();

        for line in &lines {
            parser.parse_line(line);
        }

        let event = parser.finish().unwrap();
        assert_eq!(event.level, "ERROR");
        assert_eq!(event.logger, "com.example.OrderService");
        assert_eq!(event.message, "Failed to process order");
        assert_eq!(event.stacktrace.len(), 2);
    }

    #[test]
    fn test_parse_multiple_errors() {
        let lines = vec![
            "2025-10-18 12:40:17 ERROR com.example.ServiceA - First error",
            "java.lang.RuntimeException",
            "   at com.example.ServiceA.run(ServiceA.java:10)",
            "",
            "2025-10-18 12:40:18 ERROR com.example.ServiceB - Second error",
            "java.lang.IllegalStateException",
            "   at com.example.ServiceB.execute(ServiceB.java:20)",
        ];

        let mut parser = LogParser::new();
        let mut events = Vec::new();

        for line in &lines {
            if let Some(event) = parser.parse_line(line) {
                events.push(event);
            }
        }

        if let Some(event) = parser.finish() {
            events.push(event);
        }

        assert_eq!(events.len(), 2);
        assert_eq!(events[0].logger, "com.example.ServiceA");
        assert_eq!(events[1].logger, "com.example.ServiceB");
    }

    #[test]
    fn test_detect_root_cause() {
        let lines = vec![
            "2025-10-18 12:40:17 ERROR com.example.Service - Error occurred",
            "java.lang.RuntimeException: Outer exception",
            "   at com.example.Service.method(Service.java:10)",
            "Caused by: java.lang.NullPointerException: Null value found",
            "   at com.example.Service.helper(Service.java:20)",
        ];

        let mut parser = LogParser::new();

        for line in &lines {
            parser.parse_line(line);
        }

        let event = parser.finish().unwrap();
        assert!(event.root_cause.is_some());
        assert!(event.root_cause.unwrap().contains("NullPointerException"));
    }
}
