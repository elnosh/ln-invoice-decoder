use lightning_invoice::Bolt11Invoice;
use serde::Serialize;
use std::env;
use std::str::FromStr;

#[derive(Serialize)]
struct Invoice {
    payment_hash: String,
    description: String,
    amount_msat: Option<u64>,
    public_key: String,
    expiry_time: u64,
    min_final_cltv_expiry_delta: u64,
    route_hints: Vec<Vec<RouteHintHop>>,
    network: String,
}

#[derive(Serialize)]
struct RouteHintHop {
    src_node_id: String,
    short_channel_id: u64,
    base_fee: u32,
    proportional_fee: u32,
    cltv_expiry_delta: u16,
    htlc_minimum_msat: Option<u64>,
    htlc_maximum_msat: Option<u64>,
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let invoice_str = args[1].clone();

    let invoice = match Bolt11Invoice::from_str(&invoice_str) {
        Ok(invoice) => invoice,
        Err(err) => {
            eprintln!("Failed to parse invoice: {:?}", err);
            return;
        }
    };

    let invoice_route_hints = invoice.route_hints();
    let mut route_hints: Vec<Vec<RouteHintHop>> = Vec::with_capacity(invoice_route_hints.len());
    for hint in invoice_route_hints {
        let mut route_hint: Vec<RouteHintHop> = Vec::with_capacity(hint.0.len());
        for r in hint.0 {
            route_hint.push(RouteHintHop {
                src_node_id: r.src_node_id.to_string(),
                short_channel_id: r.short_channel_id,
                base_fee: r.fees.base_msat,
                proportional_fee: r.fees.proportional_millionths,
                cltv_expiry_delta: r.cltv_expiry_delta,
                htlc_minimum_msat: r.htlc_minimum_msat,
                htlc_maximum_msat: r.htlc_maximum_msat,
            });
        }
        route_hints.push(route_hint);
    }

    let json = Invoice {
        payment_hash: invoice.payment_hash().to_string(),
        description: invoice.description().to_string(),
        amount_msat: invoice.amount_milli_satoshis(),
        public_key: invoice.get_payee_pub_key().to_string(),
        expiry_time: invoice.expiry_time().as_secs(),
        min_final_cltv_expiry_delta: invoice.min_final_cltv_expiry_delta(),
        route_hints,
        network: invoice.network().to_string(),
    };

    println!(
        "{}",
        serde_json::to_string_pretty(&json).expect("JSON serialization failed")
    );
}
