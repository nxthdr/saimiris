//! Unit tests for client utilities (CSV parsing, batching)
use caracat::models::{Probe, L4};
use saimiris::client::handler::read_probes_from_csv;
use saimiris::client::producer::create_messages;
use std::io::Cursor;
use std::net::IpAddr;

#[test]
fn test_read_probes_from_csv_valid() {
    // CSV for a single probe: dst_addr,src_port,dst_port,ttl,protocol
    let csv = "::1,1234,4321,64,ICMP\n";
    let cursor = Cursor::new(csv);
    let result = read_probes_from_csv(cursor);
    assert!(result.is_ok(), "CSV parse error: {:?}", result);
    let probes = result.unwrap();
    assert_eq!(probes.len(), 1);
    let p = &probes[0];
    assert_eq!(p.dst_addr, "::1".parse::<IpAddr>().unwrap());
    assert_eq!(p.src_port, 1234);
    assert_eq!(p.dst_port, 4321);
    assert_eq!(p.ttl, 64);
    assert_eq!(p.protocol, L4::ICMP);
}

#[test]
fn test_read_probes_from_csv_all_protocols_and_families() {
    let csv = "8.8.8.8,24000,33434,1,UDP\n\
               2001:db8::1,24000,33434,32,ICMPv6\n\
               1.1.1.1,0,0,255,ICMP\n";
    let probes = read_probes_from_csv(Cursor::new(csv)).unwrap();
    assert_eq!(probes.len(), 3);
    assert_eq!(probes[0].dst_addr, "8.8.8.8".parse::<IpAddr>().unwrap());
    assert_eq!(probes[0].protocol, L4::UDP);
    assert_eq!(probes[1].dst_addr, "2001:db8::1".parse::<IpAddr>().unwrap());
    assert_eq!(probes[1].protocol, L4::ICMPv6);
    assert_eq!(probes[2].ttl, 255);
    assert_eq!(probes[2].protocol, L4::ICMP);
}

#[test]
fn test_read_probes_from_csv_trims_whitespace_and_skips_blank_lines() {
    let csv = " 1.1.1.1 , 1 , 2 , 3 , ICMP \n\n9.9.9.9,1,2,3,UDP\n";
    let probes = read_probes_from_csv(Cursor::new(csv)).unwrap();
    assert_eq!(probes.len(), 2);
    assert_eq!(probes[0].dst_addr, "1.1.1.1".parse::<IpAddr>().unwrap());
    assert_eq!(probes[1].dst_addr, "9.9.9.9".parse::<IpAddr>().unwrap());
}

#[test]
fn test_read_probes_from_csv_protocol_case_insensitive() {
    let csv = "1.1.1.1,1,2,3,icmp\n1.1.1.1,1,2,3,Udp\n::1,1,2,3,icmpv6\n";
    let probes = read_probes_from_csv(Cursor::new(csv)).unwrap();
    let protocols: Vec<L4> = probes.iter().map(|p| p.protocol).collect();
    assert_eq!(protocols, vec![L4::ICMP, L4::UDP, L4::ICMPv6]);
}

#[test]
fn test_read_probes_from_csv_invalid_fields() {
    let cases = [
        "1.1.1.1,1,2,3,TCP",                       // unsupported protocol
        "1.1.1.1,1,2,256,ICMP",                    // ttl overflows u8
        "1.1.1.1,70000,2,3,ICMP",                  // port overflows u16
        "not-an-ip,1,2,3,ICMP",                    // bad address
        "1.1.1.1,1,2,3",                           // missing field
        "dst_addr,src_port,dst_port,ttl,protocol", // header row
    ];
    for csv in cases {
        assert!(
            read_probes_from_csv(Cursor::new(csv)).is_err(),
            "expected error for {:?}",
            csv
        );
    }
}

#[test]
fn test_read_probes_from_csv_empty() {
    let csv = "";
    let cursor = Cursor::new(csv);
    let result = read_probes_from_csv(cursor);
    assert!(result.is_ok());
    assert!(result.unwrap().is_empty());
}

#[test]
fn test_read_probes_from_csv_malformed() {
    let csv = "not,a,probe\n";
    let cursor = Cursor::new(csv);
    let result = read_probes_from_csv(cursor);
    assert!(result.is_err());
}

#[test]
fn test_create_messages_empty() {
    let probes: Vec<Probe> = vec![];
    let batches = create_messages(probes, 100);
    assert!(batches.is_empty());
}
