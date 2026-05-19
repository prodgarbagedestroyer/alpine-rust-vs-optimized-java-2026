wrk.method = "POST"
wrk.body = '{"customer_id":"bench_user","items":[{"product_id":"widget","quantity":2,"price_cents":1500}],"shipping_address":"123 Benchmark St"}'
wrk.headers["Content-Type"] = "application/json"
