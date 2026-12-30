// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What the operator of a cloud does on its machine.

use qrace_cloud::create_token;

use crate::utils::TestCloud;

#[tokio::test]
async fn an_operator_makes_a_token_for_someone_who_never_signed_in() {
    let cloud = TestCloud::start("accounts.qpu_seconds = 60").await;

    let token = create_token(&cloud.config, "ada@example.com", 7).await;
    let again = create_token(&cloud.config, "Ada@example.com", 7).await;

    for token in [token, again] {
        let answer = cloud.get_with(&token.unwrap(), "/api/v1/jobs").await;
        assert_eq!(answer.json()["data"], serde_json::json!([]));
    }
}

#[tokio::test]
async fn an_operator_is_told_what_is_wrong_with_a_token() {
    let cloud = TestCloud::start("accounts.max_token_days = 10").await;

    for (email, days, reason) in [
        ("ada", 7, "\"ada\" is no email"),
        ("ada@example.com", 11, "a token lives from 1 to 10 days"),
    ] {
        let refused = create_token(&cloud.config, email, days).await;
        assert_eq!(refused.unwrap_err().to_string(), reason);
    }
}
