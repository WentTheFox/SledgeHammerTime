<?php

return [
  'translations' => [
    'title' => 'เนื้อหาที่ถูกแปลแล้ว',
    'text' => 'โปรเจ็กต์นี้มีการแปลภาษาโดยผู้แปลอาสาและสมาชิกคนอื่น ๆ ในชุมชน การแปลเหล่านี้จัดทำขึ้นเพื่อความสะดวกของผู้ใช้ และอาจไม่อัปเดตตามต้นฉบับเสมอไป
ในทุกกรณี ให้ถือว่า <1>เวอร์ชั่นภาษาต้นฉบับ</1> ของหน้านี้เป็นฉบับที่มีผลบังคับใช้อย่างเป็นทางการ',
  ],
  'lastUpdated' => 'อัปเดทล่าสุด: <1/>',
  'privacy' => [
    'heading' => 'นโยบายความเป็นส่วนตัว',
    'operator' => '<0/> (“เรา”, “ผู้พัฒนา”, หรือ “ของเรา”) เป็นผู้ดำเนินงานเว็บไซต์ HammerTime (หรือ “ไซต์”) และ HammerTimeBot (“บอท” หรือ “แอป”) ซึ่งรวมกันเรียกว่า โปรเจ็ค HammerTime (“โปรเจ็ค”)
หน้านี้จัดทำขึ้นเพื่อแจ้งให้คุณทราบถึงนโยบายของเราเกี่ยวกับการเก็บรวบรวม การใช้ และการเปิดเผยข้อมูลส่วนบุคคลที่เราได้รับจากผู้ใช้ของโปรเจ็ค (“คุณ”, “ผู้ใช้”, หรือรวมกันคือ “ผู้ใช้งาน”)',
    'notAffiliated' => 'แม้ว่า ชื่อ “HammerTime” (“ชื่อโปรเจ็กต์”) จะได้แรงบันดาลใจมาจากชื่อเดิม “Hammer & Chisel” ของบริษัท Discord, Inc. (“Discord”)<1/>
แต่โปรเจ็กต์นี้ ไม่มีความเกี่ยวข้อง ไม่อยู่ภายใต้ความร่วมมือ หรือการเชื่อมโยงใด ๆ กับทั้ง Discord และ M.C. Hammer ซึ่งเป็นศิลปินที่มีเพลง<3/>ซึ่งมีวลีนี้ปรากฏอย่างโดดเด่น
ผู้พัฒนา ไม่ได้ถือสิทธิ์เครื่องหมายการค้า หรือ ลิขสิทธิ์ใด ๆ เหนือชื่อของโปรเจ็กต์นี้',
    'infoCollection' => [
      'heading' => 'การเก็บรวบรวมและการใช้งานข้อมูล',
      'pii' => 'ขณะใช้งานโปรเจ็กต์นี้ เรา จะไม่ร้องขอหรือสนับสนุน ให้คุณให้ข้อมูลส่วนบุคคลที่สามารถระบุตัวตนของคุณได้ (“ข้อมูลส่วนบุคคล” หรือ “PII”) PII ข้อมูลส่วนบุคคลอาจรวมถึง: ชื่อของคุณ, วันเกิด, หมายเลขประจำตัวประชาชน, ตำแหน่งที่อยู่, หรือหมายเลขโทรศัพท์',
      'auth' => 'การลงชื่อเข้าใช้ดำเนินการผ่าน Discord’s OAuth 2 API (“API”) ซึ่งมีการรักษาความปลอดภัยด้วย HTTPS เช่นกัน ในระหว่างกระบวนการยืนยันตัวตนผ่าน OAuth เว็บไซต์ของเรา จะไม่ได้รับชื่อผู้ใช้หรือรหัสผ่าน แต่จะได้รับเพียงโทเค็นที่ใช้สำหรับตรวจสอบตัวตนของผู้ใช้ผ่าน API นี้เท่านั้น เพื่อประสิทธิภาพในการทำงาน เราจะจัดเก็บข้อมูลพื้นฐานบางส่วนที่ได้จาก API ไว้ในระบบชั่วคราว เช่น (รหัสผู้ใช้,ชื่อผู้ใช้ปัจจุบัน,ชื่อที่แสดง และ ลิงก์รูปโปรไฟล์)',
      'linkedAccounts' => [
        'heading' => 'Linked accounts.',
        'text' => 'You can link Crowdin and GitHub accounts to your HammerTime account. For a Crowdin account we store your user ID, username, full name, avatar link, and the access tokens Crowdin issues to us, which are encrypted. For a GitHub account we only read your public profile and store your user ID, username and display name, which we update daily. We do not keep a GitHub access token, and unlinking a GitHub account deletes this information.',
      ],
      'publicCredits' => [
        'heading' => 'Public credits.',
        'text' => 'The Site credits people who have contributed translations or code to the Project by showing their name, avatar and a link to their Crowdin or GitHub profile. Translators can change or hide their credit from their profile page. Code contributors can contact us to have theirs changed or removed, as unlinking a GitHub account does not remove them from the credits.',
      ],
      'avatars' => [
        'heading' => 'Avatars.',
        'text' => 'Profile pictures shown on the Site are loaded directly from the services that host them: Discord, Crowdin, GitHub, Gravatar and Libravatar. To display them your browser connects to those services, which receive your IP address and browser information and handle it under their own privacy policies.',
      ],
      'removal' => 'ข้อมูลเหล่านี้จะ ไม่ถูกลบออกจากฐานข้อมูลของเราโดยอัตโนมัติ หากคุณปิดใช้งานบัญชี Discord ของคุณ
ดังนั้น หากคุณต้องการให้เราลบข้อมูลของคุณ โปรดติดต่อเราโดยตรง เพื่อดำเนินการลบข้อมูลดังกล่าว',
    ],
    'logData' => [
      'heading' => 'ข้อมูลบันทึก',
      'browserInfo' => 'เราจะเก็บข้อมูลที่เบราว์เซอร์ของคุณส่งมาเมื่อคุณเข้าชมเว็บไซต์ของเรา (“ข้อมูลบันทึก”) ข้อมูลบันทึกนี้อาจประกอบด้วยข้อมูล เช่น ที่อยู่ IP ของคอมพิวเตอร์ของคุณ, ระบบปฏิบัติการ, ประเภทและเวอร์ชันของเบราว์เซอร์, หน้าที่คุณเข้าชมในเว็บไซต์ของเรา, รวมถึง เวลาและวันที่ที่คุณเข้าชม',
      'thirdParty' => 'ข้อมูลบันทึกนี้จะถูกจัดเก็บไว้เฉพาะภายในเซิร์ฟเวอร์ของเราเท่านั้น และจะ ไม่ถูกเปิดเผยหรือแบ่งปันให้กับบุคคลภายนอก ข้อมูลดังกล่าวจะถูกใช้เพื่อ วัตถุประสงค์ในการวิเคราะห์และแก้ไขปัญหาทางเทคนิคเท่านั้น และจะถูกเปิดเผยต่อ หน่วยงานบังคับใช้กฎหมาย ก็ต่อเมื่อมีการร้องขออย่างเป็นทางการเท่านั้น
ข้อมูลบันทึกจะถูกเก็บรักษาไว้ ไม่เกิน 14 วัน ก่อนที่จะถูกลบออกจากระบบ',
      'debugging' => 'บอทสามารถรับการโต้ตอบจากผู้ใช้ผ่านไคลเอนต์ Discord ได้ ซึ่งรวมถึงคำสั่งแบบ สแลช และ คำสั่งจากเมนู (“การกระทำ”, “คำสั่ง” หรือรวมเรียกว่า “คำสั่งต่างๆ”) คำสั่งแบบสแลช อาจมีการใช้ ตัวเลือก ซึ่งเป็นข้อมูลแบบคู่คีย์-ค่าที่ผู้ใช้ระบุเพิ่มเติม ("ตัวเลือก")บอทจะบันทึกการใช้งานคำสั่งไว้เพื่อวัตถุประสงค์ในการดีบักเท่านั้น โดยบันทึกข้อมูลดังต่อไปนี้:ชื่อผู้ใช้ Discord และ รหัสตัวเลขเฉพาะ ("ID") ของผู้ที่เรียกใช้คำสั่งชื่อของคำสั่ง (รวมถึงตัวเลือกทั้งหมดที่ใช้) ไอดีของเซิร์ฟเวอร์ ที่มีการเรียกใช้คำสั่งนั้น ข้อมูลเหล่านี้จะถูกจัดเก็บไว้ในเซิร์ฟเวอร์ของโปรเจ็กต์เป็นระยะเวลา ไม่เกิน 30 วันและสามารถเข้าถึงได้เฉพาะโดย นักพัฒนาเท่านั้น',
      'noPii' => 'เมื่อคุณเรียกใช้คำสั่ง ควรหลีกเลี่ยงการใส่ข้อมูลส่วนบุคคลใด ๆ ลงไป
เนื่องจากข้อมูลบางส่วนอาจถูกเก็บไว้ใน บันทึกการทำงานของแอปพลิเคชัน หากคุณต้องการให้เราช่วยลบหรือจัดการข้อมูลดังกล่าว โปรดติดต่อเราผ่านช่องทางที่ระบุไว้ในตอนท้ายของเอกสารนี้',
    ],
    'performance' => [
      'heading' => 'Performance Monitoring',
      'intro' => 'To find errors and slow pages we record performance traces: short records of how a request to the Site was handled.',
      'serverTraces' => 'A trace of a request to the Site contains the address of the page requested (including its query string), the browser type (user agent), timings, the structure of the database queries involved (which can include identifiers of records) and whether the request was made by a logged in user (but not which one). The values of query parameters that look like credentials (such as codes, tokens and keys) are replaced before storage, and IP addresses are not included in traces.',
      'legalBasis' => 'We do this based on our legitimate interest in keeping the Site working and fast (<1>GDPR Article 6(1)(f)</1>).',
      'reporting' => 'When a request fails, the reference (trace ID) of its trace is shown in a message, so that you can include it when reporting the problem.',
      'retention' => 'Traces are kept for 14 days and then discarded automatically. They are stored only on our own server, can only be read by the Developer and are not shared with any third party. As individual traces cannot be deleted before they expire, a request to remove them is fulfilled by their expiry.',
    ],
    'optOut' => [
      'heading' => 'Opt Out of Performance Monitoring',
      'intro' => 'You can opt out of performance monitoring at any time using the form below. While you are opted out, no performance traces of your visits are recorded on our server.',
      'cookie' => 'Your choice is remembered in a cookie on your device. Its expiry is renewed each time you open a page of the Site while you are opted out, and clearing your cookies removes your choice.',
      'cookieLongest' => 'The cookie stays on this device for the longest time your browser allows.',
      'cookieExpiry' => 'The cookie stays on this device for the longest time your browser allows, which currently means it expires <1/>.',
      'label' => 'Do not record performance traces of my visits',
      'statusOptedOut' => 'You are currently opted out on this device.',
      'statusNotOptedOut' => 'You are currently not opted out on this device.',
      'saved' => 'Your choice was saved.',
    ],
    'telemetry' => [
      'heading' => 'ข้อมูลการใช้งานและสถิติ',
      'statsCollection' => 'เพื่อประเมินรูปแบบการใช้งานของบอท และใช้เป็นแนวทางในการตัดสินใจพัฒนา (เช่น การเพิ่มหรือลบฟีเจอร์) ระบบอาจเก็บข้อมูลเฉพาะชุดหนึ่งเกี่ยวกับคำสั่งและการใช้งานของคำสั่งเหล่านั้น (“ข้อมูลการใช้งาน”)
ข้อมูลการใช้งานจะถูกจำกัดเฉพาะ ชื่อคำสั่งและตัวเลือกที่ถูกใช้งาน รวมถึง เวลาที่มีการใช้งาน เท่านั้น โดย จะไม่มีข้อมูลที่สามารถระบุตัวตนได้ (เช่น รหัสเซิร์ฟเวอร์หรือรหัสผู้ใช้ และ จะไม่บันทึกค่าที่ผู้ใช้กรอกใด ๆ ทำให้ข้อมูลนี้ ไม่สามารถระบุตัวบุคคลได้อย่างสมบูรณ์) ข้อมูลการใช้งานจะถูกจัดเก็บไว้โดยไม่มีกำหนดเวลา และสถิติที่ได้จากข้อมูลเหล่านี้อาจถูกนำมา แสดงผลหรือเผยแพร่ต่อสาธารณะในรูปแบบสรุปรวม',
      'telemetryOptOut' => 'โดยการใช้งานโปรเจ็กต์นี้ ผู้ใช้จะถือว่ายินยอมให้มีการเก็บข้อมูลการใช้งานเป็นค่าเริ่มต้น
หากผู้ใช้ต้องการ ปฏิเสธหรือยกเลิกการเก็บข้อมูลการใช้งานสามารถระบุความต้องการของตนได้ผ่านตัวเลือกที่เหมาะสมบนหน้า <1/>',
    ],
    'cookies' => [
      'heading' => 'คุกกี้',
      'intro' => 'คุกกี้ คือ ไฟล์ที่มีข้อมูลขนาดเล็ก ซึ่งถูกส่งจากเว็บไซต์ไปยังเบราว์เซอร์ของคุณ และถูกจัดเก็บไว้ในฮาร์ดไดรฟ์บนคอมพิวเตอร์ของคุณ',
      'disable' => 'เราใช้ “คุกกี้” เพื่อเก็บรักษาข้อมูลบางอย่าง
คุณสามารถตั้งค่าเบราว์เซอร์ของคุณให้ ปฏิเสธคุกกี้ทั้งหมด หรือให้ แจ้งเตือนเมื่อมีการส่งคุกกี้ ได้
อย่างไรก็ตาม หากคุณไม่ยอมรับการใช้คุกกี้ บางส่วนของเว็บไซต์ของเราอาจไม่สามารถใช้งานได้',
      'optOut' => 'If you opt out of performance monitoring, a cookie remembering your choice is stored on your device for the longest time your browser allows, as its expiry is renewed each time you open a page of the Site.',
      'session' => 'สำหรับผู้ใช้ที่เข้าสู่ระบบแล้ว เว็บไซต์จะใช้ คุกกี้แบบถาวร เพื่อจดจำสถานะการเข้าสู่ระบบต่อเนื่องระหว่างการใช้งานเบราว์เซอร์เป็นเวลา 30 วัน
หากคุณไม่ต้องการให้ระบบจำการเข้าสู่ระบบอีกต่อไป คุณสามารถ ออกจากระบบ หรือ ล้างคุกกี้ ที่เว็บไซต์ของเราตั้งค่าไว้ได้',
    ],
    'rights' => [
      'heading' => 'Your Rights',
      'intro' => 'You have the right to ask us for a copy of the personal data we hold about you, to have it corrected or erased, to restrict its processing and to receive it in a portable format. To use these rights, contact us using the methods described at the end of this document.',
      'complaint' => 'You also have the right to lodge a complaint with a data protection supervisory authority, for example in the country where you live or work. The <1>European Data Protection Board</1> lists the authorities of the EU member states.',
    ],
    'objection' => [
      'heading' => 'Right to Object',
      'text' => 'Where we process your personal data based on our legitimate interests, which includes performance monitoring, you have the right to object at any time on grounds relating to your particular situation. You can do so by opting out of performance monitoring (see above), or by contacting us.',
    ],
    'security' => [
      'heading' => 'ความปลอดภัย',
      'noGuarantee' => 'ความปลอดภัยของข้อมูลส่วนบุคคลของคุณเป็นสิ่งสำคัญสำหรับเรา
อย่างไรก็ตาม โปรดจำไว้ว่า ไม่มีวิธีการส่งข้อมูลผ่านอินเทอร์เน็ตหรือการจัดเก็บข้อมูลทางอิเล็กทรอนิกส์ใดที่ปลอดภัยได้ 100%
แม้ว่าเราจะพยายามใช้วิธีการที่ยอมรับได้ในเชิงพาณิชย์เพื่อปกป้องข้อมูลส่วนบุคคลของคุณ แต่เราไม่สามารถรับประกันความปลอดภัยได้อย่างสมบูรณ์',
      'httpsCloudFlare' => 'เว็บไซต์นี้ใช้ HTTPS พร้อมกับชุดการเข้ารหัส TLS สมัยใหม่ เพื่อปกป้องความสมบูรณ์และความปลอดภัยของข้อมูลระหว่างเบราว์เซอร์ของคุณกับเว็บไซต์ของเรา
อย่างไรก็ตาม เราใช้บริการ Reverse Proxy ของ CloudFlare ซึ่งหมายความว่าข้อมูลบางส่วนที่ส่งมายังเว็บไซต์ของเราอาจผ่านเซิร์ฟเวอร์ของ CloudFlare ก่อน
ทั้งนี้ CloudFlare ดำเนินการภายใต้นโยบายความเป็นส่วนตัวของตนเอง<1>นโยบายความเป็นส่วนตัว</1>',
      'breachNotify' => 'ในกรณีที่เกิดเหตุการณ์ละเมิดความปลอดภัยผู้ใช้ทุกคนจะได้รับการแจ้งเตือนภายใน 24 ชั่วโมงหลังจากการตรวจพบเหตุการณ์โดยจะมีการประกาศผ่านช่องทางต่อไปนี้ ประกาศแจ้งบนเว็บไซต์นี้,การตอบกลับที่โพสต์โดยบอท และประกาศในเซิร์ฟเวอร์สนับสนุน Discord ของบอท',
    ],
  ],
  'terms' => [
    'heading' => 'ข้อกำหนดและเงื่อนไข',
    'license' => 'ซอร์สโค้ดทั้งหมดของโปรเจ็กต์นี้ถูกเผยแพร่บน GitHub ตามสภาพที่เป็นอยู่ โดยไม่มีการรับประกันหรือความรับผิดใด ๆ ทั้งสิ้น
สำหรับเงื่อนไขการอนุญาตใช้งานฉบับเต็ม โปรดดูที่ <1>ใบอนุญาต MIT</1> ซึ่งมีสำเนาอยู่ในแต่ละพื้นที่เก็บซอร์สโค้ด
เงื่อนไขที่ระบุไว้ด้านล่างนี้ ใช้กับเวอร์ชันของโปรเจ็กต์ที่โฮสต์โดยนักพัฒนา (“อินสแตนซ์”) เท่านั้น และข้อจำกัดที่กำหนดไว้ในที่นี้ ไม่ถือเป็นข้อจำกัดในการใช้งานซอร์สโค้ดของโปรเจ็กต์',
    'noAbuse' => 'คุณไม่ต้องตั้งค่าระบบอัตโนมัติ เพื่อให้รันคำสั่งต่าง ๆ ผ่านอินสแตนซ์ ซ้ำ ๆ
บอทนี้ ไม่ได้ถูกออกแบบมาให้ใช้งานร่วมกับเครื่องมืออัตโนมัติอื่น เช่น บอทตัวอื่น หรือซอฟต์แวร์ใด ๆ ที่สร้างขึ้นเพื่อเลียนแบบพฤติกรรมของผู้ใช้จริง
หากคุณต้องการสร้างหรือจัดการข้อมูลโดยอัตโนมัติ ควรอ้างอิงจาก เอกสารของภาษาการเขียนโปรแกรมที่คุณใช้สำหรับบอทของคุณแทน
โดยเฉพาะเมื่อคุณต้องการ สร้างหรือจัดการค่าเวลารูปแบบ UNIX timestamps ควรศึกษาวิธีการจากเอกสารของภาษานั้น ๆ โดยตรง',
    'fuckWeb3' => 'อินสแตนซ์นี้ ต้องไม่ถูกนำไปใช้เพื่อช่วยในกระบวนการฝึกสอนโมเดลปัญญาประดิษฐ์เชิงสร้างสรรค์
รวมถึงต้องไม่ถูกใช้เพื่ออำนวยความสะดวกในการจัดกิจกรรมหรือการทำธุรกรรมที่เกี่ยวข้องกับโทเค็นที่ไม่สามารถทดแทนกันได้ (NFTs) หรือ สกุลเงินดิจิทัลใด ๆ เช่น (Ethereum,Bitcoin)',
    'accessRevocation' => 'การเข้าถึง อินสแตนซ์ ของคุณอาจถูกเพิกถอนด้วยเหตุผลใดก็ตาม (หรือไม่มีเหตุผลเลยก็ได้) ขึ้นอยู่กับดุลยพินิจของนักพัฒนา เหตุผลที่อาจทำให้ถูกเพิกถอนรวมถึงแต่ไม่จำกัดเพียง:การละเมิดข้อตกลงเหล่านี้ การใช้งานฟีเจอร์ของ อินสแตนซ์ ในทางที่ไม่เหมาะสมหรือเจตนาร้าย การข่มขู่หรือใช้ความรุนแรงต่อผู้พัฒนาหรือผู้ร่วมพัฒนาโปรเจ็กต์ และการใช้ อินสแตนซ์ เพื่อวัตถุประสงค์ที่เป็นอันตราย',
  ],
  'changes' => [
    'heading' => 'การเปลี่ยนแปลงและการแก้ไข',
    'effectiveFrom' => 'ข้อกำหนดและเงื่อนไข และนโยบายความเป็นส่วนตัว ซึ่งรวมเรียกว่า “เอกสาร” มีผลบังคับใช้ตั้งแต่วันที่อัปเดตล่าสุด และจะยังคงมีผลต่อไป เว้นแต่จะมีการเปลี่ยนแปลงในส่วนใดในอนาคต ซึ่งการเปลี่ยนแปลงนั้นจะมีผลทันทีหลังจากที่ถูกประกาศบนหน้านี้',
    'rightToChange' => 'เราขอสงวนสิทธิ์ในการอัปเดตหรือแก้ไขเอกสารเหล่านี้ได้ทุกเมื่อ และคุณควรตรวจสอบหน้านี้เป็นระยะ ๆ
การที่คุณยังคงใช้งานโปรเจ็กต์หลังจากที่เราได้เผยแพร่การแก้ไขใด ๆ ของเอกสารเหล่านี้บนหน้านี้ จะถือว่าคุณได้รับทราบการเปลี่ยนแปลงนั้นแล้ว และยินยอมที่จะปฏิบัติตามและผูกพันตามเอกสารที่ได้รับการแก้ไขแล้ว',
    'willNotify' => 'If we make any material changes to these Documents, we will notify you by placing a prominent notice on our website, which is shown for up to two weeks after the update (unless you dismiss it earlier), as well as posting an announcement in the Bot\'s Discord support server.',
  ],
  'contact' => [
    'heading' => 'ติดต่อเรา',
    'whereToContact' => 'หากคุณมีคำถามใด ๆ เกี่ยวกับเอกสารเหล่านี้ หรือประสงค์จะขอให้ลบข้อมูลส่วนบุคคล ที่เราจัดเก็บไว้ โปรดติดต่อเราผ่านทาง <1>เซิร์ฟเวอร์ Discord ของบอท</1> หรือผ่านช่องทางอื่น ๆ ที่ระบุไว้บน <3>เว็บไซต์ของนักพัฒนา</3>',
  ],
];
