function varargout = pi_value(varargin)
% PI_VALUE Call the C pi_value function.
% Usage: out = ricemath.dimensional.pi_value(group, values)
% Inputs: coherent SI units for physical values; exact structs use C field names.
% Output: numeric, text or struct; caller buffers are columns in C row order.
% Errors: ricemath:dimensional:<kind>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_dimensional_call('pi_value', varargin{:});
end
