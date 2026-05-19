wrk.method = "POST"
wrk.body = '{"customerId":"bench_user","items":[{"productId":"widget","quantity":2,"priceCents":1500}],"shippingAddress":"123 Benchmark St"}'
wrk.headers["Content-Type"] = "application/json"
