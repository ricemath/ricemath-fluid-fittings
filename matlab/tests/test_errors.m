function test_errors()
    % Verify both public error forms for each kind present in the fixtures.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input or overflow, when either form runs, then keep C details.
%! calls = {@() ricemath.fluidfittings.k_to_cv(-1, 0.1), ...
%!          @() ricemath.fluidfittings.pressure_drop(realmax, realmax, 2)};
%! kinds = {'invalid_input', 'no_value'};
%! fields = {'k', ''};
%! reasons = {'must be finite and greater than 0', ...
%!            'the result is not a finite value of the type'};
%! messages = {['invalid input k: ', reasons{1}], ['no value: ', reasons{2}]};
%! statuses = [257, 2];
%! for index = 1:2
%!     [result, fault] = calls{index}();
%!     assert(isempty(result));
%!     assert(fault.status, statuses(index));
%!     assert(fault.kind_name, kinds{index});
%!     assert(fault.field, fields{index});
%!     assert(fault.reason, reasons{index});
%!     assert(fault.message, messages{index});
%!     assert(sort(fieldnames(fault)), sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'}));
%!     try
%!         assert(~isempty(calls{index}()));
%!         error('test:missing_error', 'Expected a C status error');
%!     catch thrown
%!         assert(thrown.identifier, ['ricemath:fluidfittings:', kinds{index}]);
%!         assert(thrown.message, messages{index});
%!     end
%! end
%! % Given successful, empty or partly invalid arrays, when called, then return atomically.
%! [result, fault] = ricemath.fluidfittings.cv_to_k(1, 0.05);
%! assert(~isempty(result) && isempty(fault));
%! [result, fault] = ricemath.fluidfittings.cv_to_k([1, -1, 2], 0.05);
%! assert(isempty(result) && fault.status == 257);
%! [result, fault] = ricemath.fluidfittings.cv_to_k(zeros(0, 2), 0.05);
%! assert(size(result), [0, 2]);
%! assert(isempty(fault));
